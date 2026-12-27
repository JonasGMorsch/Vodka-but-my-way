//! Makes the two files the renderer needs beside the program, `render.pack` and `render.pipelines` (`docs/PC_RENDER.md`), out of the user's own
//! game: `make-pack <folder> <render.pack>`.
//!
//! `<folder>` is the `pipelines` folder a run of the older layer (VODKA, Sauce) keeps: `created-pipelines.bin`, every pipeline the engine
//! created, and `created-shaders.bin`, the console's containers of the programs these name. The first is the renderer's list as it is; the
//! programs of the second are translated by that layer's translator, each as the renderer asks for it: as it is, a pixel program with the
//! quad mask too, and joined with each other the mesh and pixel programs whose values do not fit.
//!
//! `--every <n>` tries one pipeline of `n` and writes nothing.
//!
//! `make-pack --over <render.pack> --choice <list> <created-shaders.bin> <new render.pack>` makes only the programs the list names and puts them in
//! the place of a pack's ([`over`]). The file is what the renderer keeps with `LARP_PC_RENDER_KEEP_PROGRAMS=1`.
//!
//! The programs are made for one maker's cards (`--card amd`, the default, or `nvidia`): the widest wave and a few forms differ.
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::io::Write;
use std::path::Path;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};

use hustler_pc::render::bindings::Bindings;
use hustler_pc::render::desc::Stage;
use hustler_pc::render::{joined, rootsig, translated};
use larp_shader::emit::{self, HostShader};

mod over;

/// The stages by their number in a pack, and the two forms.
const STAGES: [Stage; 5] = [Stage::Quad, Stage::Vertex, Stage::Pixel, Stage::Compute, Stage::Mesh];
const USUAL: u8 = 0;
const JOINED: u8 = 2;

/// The stages by their number in the list of pipelines.
const VERTEX: u8 = 0;
const PIXEL: u8 = 1;
const COMPUTE: u8 = 5;
const MESH: u8 = 7;

/// A program in the pack: hash (or a joined one's key), the stage's number, the form.
type Key = (u64, u8, u8);

struct Made {
    data: Vec<u8>,
    code: Vec<u8>,
    bindings: Option<Bindings>,
}

impl Made {
    /// Its row in a pack, without where it lies.
    fn row(&self, (hash, stage, form): Key) -> [u8; over::ROW] {
        let mut row = [0; over::ROW];
        row[..8].copy_from_slice(&hash.to_le_bytes());
        row[8..10].copy_from_slice(&[stage, form]);
        row[12..16].copy_from_slice(&(self.code.len() as u32).to_le_bytes());
        row[24..40].copy_from_slice(&blake3::hash(&self.data).as_bytes()[..16]);
        row[40..48].copy_from_slice(&blake3::hash(&self.code).as_bytes()[..8]);
        row[48..52].copy_from_slice(&(self.data.len() as u32).to_le_bytes());
        row
    }
}

fn number(stage: Stage) -> u8 {
    STAGES.iter().position(|&s| s == stage).expect("all of them") as u8
}

/// The records of a file behind their lengths.
fn records<'a>(file: &'a [u8], tag: &[u8; 8], what: &str) -> Result<Vec<&'a [u8]>, String> {
    let mut rest = file.strip_prefix(tag).ok_or_else(|| format!("{what}: another kind of file"))?;
    let mut out = Vec::new();
    while let Some((len, behind)) = rest.split_first_chunk::<4>() {
        // (A run that was killed may have left the last one short.)
        let Some((record, next)) = behind.split_at_checked(u32::from_le_bytes(*len) as usize) else { break };
        out.push(record);
        rest = next;
    }
    Ok(out)
}

/// The programs a pipeline's record names: stage, hash.
fn programs(record: &[u8]) -> Vec<(u8, u64)> {
    let count = usize::from(record.first().copied().unwrap_or(0));
    record[1.min(record.len())..].chunks_exact(9).take(count).map(|p| (p[0], u64::from_le_bytes(p[1..].try_into().expect("eight")))).collect()
}

/// `make` for every one of `all`, on as many threads, with what became of each in the same order.
fn each<T: Sync, R: Send>(all: &[T], threads: usize, what: &str, make: impl Fn(&T) -> Result<R, String> + Sync) -> Vec<Result<R, String>> {
    let (next, out) = (AtomicUsize::new(0), Mutex::new(Vec::with_capacity(all.len())));
    let work = || {
        while let Some((i, one)) = Some(next.fetch_add(1, Relaxed)).and_then(|i| Some((i, all.get(i)?))) {
            let made = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| make(one))).unwrap_or_else(|_| Err("the translator panicked".to_owned()));
            out.lock().unwrap().push((i, made));
            if i % 2000 == 0 {
                eprintln!("{what}: {i} of {}", all.len());
            }
        }
    };
    std::thread::scope(|s| {
        for _ in 0..threads {
            // (The translator goes deep.)
            std::thread::Builder::new().stack_size(256 << 20).spawn_scoped(s, work).expect("a thread");
        }
    });
    let mut out = out.into_inner().unwrap();
    out.sort_by_key(|(i, _)| *i);
    out.into_iter().map(|(_, made)| made).collect()
}

fn made(shader: Result<HostShader, larp_shader::ShaderError>) -> Result<Made, String> {
    let shader = shader.map_err(|e| format!("not translated: {e}"))?;
    let data = translated::write(&shader).map_err(|e| format!("no binding data: {e}"))?;
    let bindings = Bindings::read(&data).map_err(|e| format!("the renderer refuses it: {e}"))?;
    Ok(Made { data, code: shader.dxil, bindings: Some(bindings) })
}

/// A reason without its numbers, to count alike ones together.
fn kind(why: &str) -> String {
    let mut out = String::new();
    for c in why.chars() {
        match c {
            '0'..='9' if out.ends_with('#') => {}
            '0'..='9' => out.push('#'),
            c => out.push(c),
        }
    }
    out.truncate(out.char_indices().nth(150).map_or(out.len(), |(i, _)| i));
    out
}

fn tell(what: &str, failed: &[(String, String)]) {
    let mut kinds: BTreeMap<String, Vec<&str>> = BTreeMap::new();
    failed.iter().for_each(|(name, why)| kinds.entry(kind(why)).or_default().push(name));
    let mut kinds: Vec<_> = kinds.into_iter().collect();
    kinds.sort_by_key(|(_, names)| std::cmp::Reverse(names.len()));
    println!("{what}: {} failed", failed.len());
    if std::env::var_os("MAKE_PACK_NAMES").is_some() {
        failed.iter().for_each(|(name, why)| println!("FAILED {name}: {why}"));
    }
    for (why, names) in kinds.iter().take(25) {
        println!("  {:6}  {why}   ({})", names.len(), names[..names.len().min(3)].join(", "));
    }
}

fn write(path: &Path, all: &BTreeMap<Key, Made>) -> std::io::Result<u64> {
    // (Under another name until it is whole.)
    let partial = path.with_extension("partial");
    let mut to = std::io::BufWriter::new(std::fs::File::create(&partial)?);
    to.write_all(b"HUSTLER2")?;
    to.write_all(&(all.len() as u32).to_le_bytes())?;
    to.write_all(&[0; 4])?;
    let mut at = (16 + 56 * all.len()) as u64;
    for (key, m) in all {
        let mut row = m.row(*key);
        row[16..24].copy_from_slice(&at.to_le_bytes());
        to.write_all(&row)?;
        at += (m.data.len() + m.code.len()) as u64;
    }
    for m in all.values() {
        to.write_all(&m.data)?;
        to.write_all(&m.code)?;
    }
    to.flush()?;
    drop(to);
    std::fs::rename(partial, path)?;
    Ok(at)
}

fn run() -> Result<(), String> {
    let mut args = std::env::args().skip(1).collect::<Vec<_>>();
    let mut option = |name: &str| args.iter().position(|a| a == name).map(|i| args.drain(i..(i + 2).min(args.len())).nth(1).unwrap_or_default());
    let card = option("--card").unwrap_or_else(|| "amd".to_owned());
    let threads = option("--threads").and_then(|n| n.parse().ok()).unwrap_or_else(|| std::thread::available_parallelism().map_or(4, |n| n.get().saturating_sub(2).max(1)));
    let every = option("--every").and_then(|n| n.parse().ok()).unwrap_or(1usize).max(1);
    let base = option("--over").map(std::path::PathBuf::from);
    let wave = option("--wave").and_then(|n| n.parse().ok());
    let apart = option("--apart").map(std::path::PathBuf::from);
    // Programs written by hand in the place of the game's (V7's `shaders/replace`, compiled): with their files beside them, as that layer reads them.
    let by_hand = option("--written");
    if let Some(folder) = &by_hand {
        // SAFETY: nothing else runs yet.
        unsafe { std::env::set_var("LARP_SHADER_REPLACE", folder) };
        larp_gpu::shader_replace::open()?;
    }
    let replaced = |code: &[u8], hash: u64, stage: Stage, without: emit::Strips| {
        // (Draws with the quad mask keep the translation's own form, as there.)
        let name = [(Stage::Vertex, "vertex"), (Stage::Pixel, "pixel"), (Stage::Compute, "compute"), (Stage::Mesh, "mesh")].iter().find(|s| s.0 == stage)?.1;
        let hash = format!("{hash:016x}");
        if by_hand.is_none() || !larp_gpu::shader_replace::has(&hash, name) {
            return None;
        }
        let translated = emit::with_postfx_strips(without, || emit::with_promote_cbvs_disabled(|| emit::translate(code))).map_err(|e| format!("not translated: {e}"));
        larp_gpu::shader_replace::for_pack(code, &hash, name, translated, without)
    };
    // `--without depth_of_field,vignette,dark_edges,heat_haze`: the screen effects the player's settings leave out, as V7's own translations do.
    let without = option("--without").unwrap_or_default();
    let left_out = |name: &str| without.split(',').any(|w| w.trim() == name);
    let without = emit::Strips { vignette: left_out("vignette"), gradient: left_out("dark_edges"), dof: left_out("depth_of_field"), heat_haze: left_out("heat_haze") };
    let kept_away = std::env::var("MAKE_PACK_NOT_WRITTEN").unwrap_or_default();
    let choice = match option("--choice") {
        Some(list) => over::Choice::parse(&std::fs::read_to_string(&list).map_err(|e| format!("{list}: {e}"))?, &card)?,
        None if base.is_some() => return Err("--over needs --choice <list>".to_owned()),
        None => over::Choice::default(),
    };
    let [folder, to] = &args[..] else { return Err("make-pack [--card amd|rdna2|rdna3|rdna4|nvidia] [--threads <n>] [--every <n>] <pipelines folder> <render.pack>".to_owned()) };
    let (folder, to) = (Path::new(folder), Path::new(to));
    let amd = match card.as_str() {
        "amd" | "rdna2" | "rdna3" | "rdna4" => true,
        "nvidia" => false,
        other => return Err(format!("programs for a card of {other}?")),
    };
    // What the older layer tells its translator when it has found the card (`larp-gpu`, `host.rs`), before the first program.
    translated::for_card(amd, card == "rdna2");
    // (`--wave 32`: compute programs of 64 lanes as two waves of 32, on a card that has waves of 64: for comparisons.)
    if let Some(lanes) = wave {
        emit::set_host_max_wave(lanes);
    }

    let read = |name: &str| std::fs::read(folder.join(name)).map_err(|e| format!("{}: {e}", folder.join(name).display()));
    // (Over a pack: `folder` is the file of the programs, and the pipelines are those beside that pack.)
    let (list, containers) = match &base {
        Some(base) => {
            let beside = base.with_extension("pipelines");
            let of = |path: &Path| std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()));
            (of(&beside)?, of(folder)?)
        }
        None => (read("created-pipelines.bin")?, read("created-shaders.bin")?),
    };
    let mut base = base.map(|path| over::Base::open(&path).map(|base| base.for_rx_9000(card == "rdna4"))).transpose()?;
    // (`--every 40`: one pipeline of forty, for a quick look.)
    let pipelines: Vec<_> = records(&list, b"VICPSOS1", "the list of pipelines")?.into_iter().step_by(every).map(programs).collect();
    let containers: HashMap<u64, &[u8]> = records(&containers, b"VICPSHD1", "the containers")?
        .into_iter()
        .map(|c| (u64::from_be_bytes(*blake3::hash(c).as_bytes().first_chunk().expect("thirty-two are more")), c))
        .collect();
    let of = |hash: u64| containers.get(&hash).copied().ok_or_else(|| "its container is not in the file".to_owned());

    // As they are, and with the quad mask.
    let named: BTreeSet<(u8, u64)> = pipelines.iter().flatten().copied().collect();
    let mut wanted: Vec<(u64, Stage)> = Vec::new();
    for &(stage, hash) in &named {
        match stage {
            VERTEX => wanted.push((hash, Stage::Vertex)),
            PIXEL => wanted.extend([(hash, Stage::Pixel), (hash, Stage::Quad)]),
            COMPUTE => wanted.push((hash, Stage::Compute)),
            MESH => wanted.push((hash, Stage::Mesh)),
            other => return Err(format!("a program of stage number {other}")),
        }
    }
    if base.is_some() {
        wanted.retain(|&(hash, stage)| choice.ours(hash, number(stage)));
    }
    println!("{} pipelines of {} programs, {} containers; {} programs to make for {card}", pipelines.len(), named.len(), containers.len(), wanted.len());
    // As the list asks for it.
    let as_listed = |hash: u64, stage: Stage, make: &dyn Fn() -> Result<Made, String>| {
        emit::with_exact_products(choice.exact(hash, number(stage)), make)
    };
    let stripped = AtomicUsize::new(0);
    let written: Mutex<BTreeSet<(u64, Stage)>> = Mutex::default();
    let results = each(&wanted, threads, "programs", |&(hash, stage)| {
        let code = of(hash)?;
        let without = if without == emit::Strips::default() { without } else { emit::postfx_strips_for(code, without) };
        if without != emit::Strips::default() {
            stripped.fetch_add(1, Relaxed);
        }
        if !kept_away.contains(&format!("{hash:016x}"))
            && let Some(host) = replaced(code, hash, stage, without)
        {
            match host.and_then(|host| made(Ok(host))) {
                Ok(made) => {
                    written.lock().unwrap().insert((hash, stage));
                    return Ok(made);
                }
                Err(why) => println!("written by hand, not taken: {hash:016x} {stage:?}: {why}"),
            }
        }
        let translate = || if stage == Stage::Quad { emit::translate_quad_masked(code) } else { emit::translate(code) };
        emit::with_postfx_strips(without, || as_listed(hash, stage, &|| made(translate())))
    });
    let (mut all, mut failed): (BTreeMap<Key, Made>, Vec<(String, String)>) = Default::default();
    for (&(hash, stage), made) in wanted.iter().zip(results) {
        match made {
            Ok(m) => drop(all.insert((hash, number(stage), USUAL), m)),
            Err(why) => failed.push((format!("{stage:?} {hash:016x}"), why)),
        }
    }
    tell("programs", &failed);
    let written = written.into_inner().unwrap();
    println!("written by hand: {} programs; without screen effects: {}", written.len(), stripped.into_inner());

    if let Some(folder) = &apart {
        let write = |(&(hash, stage, _), m): (&Key, &Made)| {
            let file = folder.join(hustler_pc::render::pack::file(hash, STAGES[usize::from(stage)]));
            std::fs::write(file.with_added_extension("bindings"), &m.data).and_then(|()| std::fs::write(file.with_added_extension("dxil"), &m.code))
        };
        std::fs::create_dir_all(folder).and_then(|()| all.iter().try_for_each(write)).map_err(|e| format!("{}: {e}", folder.display()))?;
        println!("{} programs, for LARP_PC_RENDER_SWAP={}", all.len(), folder.display());
        return Ok(());
    }

    // Joined with each other.
    let pairs: BTreeSet<(u64, u64)> = pipelines
        .iter()
        .filter_map(|p| Some((p.iter().find(|p| p.0 == MESH)?.1, p.iter().find(|p| p.0 == PIXEL)?.1)))
        .collect();
    let pairs: Vec<(u64, u64)> = pairs.into_iter().filter(|&(mesh, _)| all.contains_key(&(mesh, number(Stage::Mesh), USUAL))).collect();
    // (A joined program has what it reads beside its usual form: one written by hand reads other things.)
    let by_hand = |&&(mesh, pixel): &&(u64, u64)| written.contains(&(mesh, Stage::Mesh)) || written.contains(&(pixel, Stage::Pixel));
    println!("joined pairs with a program written by hand: {}", pairs.iter().filter(by_hand).count());
    let results = each(&pairs, threads, "pairs", |&(mesh, pixel)| {
        let (m, p) = (of(mesh)?, of(pixel)?);
        let usual = &all[&(mesh, number(Stage::Mesh), USUAL)];
        {
            let exact = choice.exact(mesh, number(Stage::Mesh));
            let Some(joined) = emit::with_exact_products(exact, || emit::link_mesh(m, &usual.code, p, false)).map_err(|e| format!("the mesh program: {e}"))? else { return Ok(None) };
            let key = mesh ^ emit::link_key(m, p).map_err(|e| format!("its key: {e}"))?;
            let mut out = vec![((key, number(Stage::Mesh), JOINED), made(Ok(joined))?, (mesh, number(Stage::Mesh), USUAL))];
            for (stage, quad) in [(Stage::Pixel, false), (Stage::Quad, true)] {
                let linked = as_listed(pixel, stage, &|| made(emit::link_pixel(p, quad, false)))?;
                out.push(((pixel, number(stage), JOINED), linked, (pixel, number(stage), USUAL)));
            }
            Ok(Some(out))
        }
    });
    let (mut failed, mut keys) = (Vec::new(), BTreeSet::new());
    for (&(mesh, pixel), made) in pairs.iter().zip(results) {
        let name = format!("{mesh:016x} with {pixel:016x}");
        match made {
            Ok(None) => {}
            Err(why) => failed.push((name, why)),
            Ok(Some(forms)) => {
                keys.insert((mesh, forms[0].0.0));
                for (key, made, usual) in forms {
                    // What a joined program reads stands with the usual form, so it must be the same.
                    if all.get(&usual).and_then(|u| u.bindings.as_ref()) != made.bindings.as_ref() {
                        failed.push((name.clone(), format!("form {key:?} reads other things than its usual form")));
                    }
                    all.insert(key, Made { data: Vec::new(), code: made.code, bindings: None });
                }
            }
        }
    }
    tell("joined pairs", &failed);
    let unknown = keys.iter().filter(|&&(mesh, key)| !joined::forms(mesh).any(|k| k == key)).count();
    println!("{} joined mesh programs, {unknown} of them under keys the renderer does not know", keys.len());

    if let Some(base) = &mut base {
        let (taken, chosen) = base.write(&all, &choice, to).map_err(|e| format!("{}: {e}", to.display()))?;
        std::fs::write(to.with_extension("pipelines"), &list).map_err(|e| format!("{}: {e}", to.display()))?;
        println!("{taken} of {chosen} chosen programs are made anew, the others are the pack's: {}", to.display());
        return if taken * 10 < chosen * 9 { Err("too few of the game's programs were there: play into the world once, then try again".to_owned()) } else { Ok(()) };
    }

    // Together, as the renderer puts them.
    let sets: BTreeSet<&Vec<(u8, u64)>> = pipelines.iter().collect();
    let sets: Vec<_> = sets.into_iter().collect();
    let results = each(&sets, threads, "pipelines", |set| {
        let mut stages = Vec::new();
        for &(stage, hash) in set.iter() {
            let stage = match stage {
                VERTEX => Stage::Vertex,
                PIXEL => Stage::Pixel,
                COMPUTE => Stage::Compute,
                _ => Stage::Mesh,
            };
            let made = all.get(&(hash, number(stage), USUAL)).ok_or("a program is missing")?;
            stages.push((stage, made.bindings.as_ref().ok_or("no bindings")?));
        }
        stages.sort_by_key(|(stage, _)| *stage == Stage::Pixel);
        rootsig::build(&stages, set.iter().any(|p| p.0 == VERTEX), false).map(|s| s.plan.dwords)
    });
    let failed: Vec<_> = sets.iter().zip(&results).filter_map(|(set, r)| Some((format!("{set:x?}"), r.as_ref().err()?.clone()))).collect();
    tell("sets of programs", &failed);
    println!("{} sets of programs, {} have a root signature", sets.len(), results.iter().filter(|r| r.is_ok()).count());

    if every > 1 {
        println!("only a part of them: no file is written");
        return Ok(());
    }
    let bytes = write(to, &all).map_err(|e| format!("{}: {e}", to.display()))?;
    let beside = to.with_extension("pipelines");
    std::fs::write(&beside, &list).map_err(|e| format!("{}: {e}", beside.display()))?;
    println!("{} programs, {} MiB: {}", all.len(), bytes >> 20, to.display());
    Ok(())
}

fn main() {
    if let Err(why) = run() {
        eprintln!("{why}");
        std::process::exit(1);
    }
}
