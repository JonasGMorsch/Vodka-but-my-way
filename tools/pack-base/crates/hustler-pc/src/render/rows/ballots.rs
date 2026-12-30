//! Where a wave may have 64 lanes, the first lane that is left is looked for among all of them.
//!
//! The pack's programs were made for waves of 32 lanes: where one goes through the values in a wave (which texture, which sampler), it takes the first lane
//! that is left from the first 32 bits of a ballot alone. A pixel program cannot ask for a width, and AMD's driver runs them with 64. When only lanes 32 to
//! 63 are left there is no such bit, the lane read is none, and what is drawn is black in blocks.
//!
//! Our translator looks at both words by itself (`larp-shader`, `look_at_both_ballot_words`, from pyrodonkey/Hustler-AMD, GPL-3.0-or-later). `make-pack` has the
//! programs it takes over from another pack do the same: behind the step that looks for the bit stand five more, and whoever read its value reads the last
//! one's. A ballot whose second word is read somewhere is left alone.
use super::view_numbers::{call, giver};
use super::*;

const FIRST_BIT: u64 = 32;
const BALLOT: u64 = 116;
const UNARY: usize = 5;
/// What a [`COMPARE`] step does: whether two are not the same.
const NOT_EQUAL: u64 = 33;
/// What a program says of itself if it uses waves.
const WAVES: u64 = 1 << 14;
/// Steps more for each.
const MORE: usize = 5;

/// Whether a program, a DXIL container, uses waves.
pub fn concern(container: &[u8]) -> bool {
    let says = |all: Container| all.part(FourCC(*b"SFI0")).and_then(|part| part.data.first_chunk().map(|eight| u64::from_le_bytes(*eight)));
    Container::parse(container).ok().and_then(says).is_some_and(|says| says & WAVES != 0)
}

/// The code of a program as the driver gets it. An error: why it is the one it was.
pub fn whole(code: Cow<'_, [u8]>) -> (Cow<'_, [u8]>, Result<(), Why>) {
    match all_whole(&code) {
        Ok(Some(new)) => (Cow::Owned(new), Ok(())),
        Ok(None) => (code, Ok(())),
        Err(why) => (code, Err(why)),
    }
}

/// A program, a DXIL container, that looks at both words. None: it has no need to change.
fn all_whole(container: &[u8]) -> Result<Option<Vec<u8>>, Why> {
    changed(container, b"both the ballots", |code| {
        let read = read(code, None)?;
        let firsts = firsts(&read);
        if firsts.is_empty() {
            return Ok(None);
        }
        let new = write(&firsts, code, &read)?;
        Ok(Some(read.with(code, &new)))
    })
}

/// Where the first bit of a ballot's first word is looked for: the step, the word, and the ballot.
struct First {
    at: usize,
    word: usize,
    ballot: usize,
}

/// Those where nobody reads the ballot's second word, and nobody else the first, rising.
fn firsts(read: &Read) -> Vec<First> {
    let body = &read.body;
    // By a ballot's value: the steps that take a word of it, and which. By a value: how often it is read.
    let (mut words, mut readers) = (HashMap::<usize, Vec<(usize, u64)>>::new(), HashMap::<usize, usize>::new());
    for at in 1..body.steps.len() {
        let step = &body.steps[at];
        values(body, at).for_each(|(_, value)| *readers.entry(value).or_default() += 1);
        if step.code == EXTRACT
            && let [_, word] = body.numbers[step.numbers.clone()]
            && let Some((_, of)) = values(body, at).next()
            && giver(body, of).and_then(|ballot| call(read, ballot)).is_some_and(|(what, _)| what == BALLOT)
        {
            words.entry(of).or_default().push((step.before, word));
        }
    }
    let mut out = Vec::new();
    for at in 1..body.steps.len() {
        let Some((FIRST_BIT, &[back])) = call(read, at) else { continue };
        let Some(word) = body.steps[at].before.checked_sub(back as usize) else { continue };
        let Some((&ballot, _)) = words.iter().find(|(_, taken)| taken.contains(&(word, 0))) else { continue };
        if readers.get(&word) == Some(&1) && words[&ballot].iter().all(|&(_, which)| which != 1) {
            out.push(First { at, word, ballot });
        }
    }
    out
}

/// The code once more with all of that in it: what stands in the function's block. `code`: where it was read.
fn write(firsts: &[First], code: &[u8], read: &Read) -> Result<Vec<u32>, Why> {
    let (body, width) = (&read.body, read.width);
    // The new constants, nought and 32, stand behind the function's own.
    let base = body.steps.get(1).map_or(0, |first| first.before);
    let moved = |value: usize| value + if value >= base { 2 } else { 0 } + MORE * firsts.partition_point(|first| body.steps[first.at].before < value);
    // Whoever reads such a bit's place reads what is chosen.
    let now = |value: usize| moved(value) + if firsts.binary_search_by_key(&value, |first| body.steps[first.at].before).is_ok() { MORE } else { 0 };
    let mut out = Written { words: Vec::with_capacity(body.numbers.len() / 2 + body.steps.len()), ..Written::default() };
    let (mut numbers, mut next) = (Vec::new(), firsts.iter().peekable());
    for (at, step) in body.steps.iter().enumerate() {
        if at == 0 {
            out.record(width, step.code, body.numbers[step.numbers.clone()].iter().copied());
            let (width_within, words) = read.constants(code, &[0, 32], false)?;
            out.block(width, CONSTANTS, width_within, words.into_iter());
            continue;
        }
        let own = moved(step.before);
        numbers.clear();
        numbers.extend_from_slice(&body.numbers[step.numbers.clone()]);
        for (i, value) in values(body, at) {
            let back = own as i64 - now(value) as i64;
            numbers[i] = if step.code == PHI { back.unsigned_abs() << 1 | u64::from(back < 0) } else { u64::from(back as u32) };
        }
        out.record(width, step.code, numbers.iter().copied());
        let Some(first) = next.next_if(|first| first.at == at) else { continue };
        // What the steps give, one behind the other: the second word, its first bit, that counted from 32, whether the first word has any, and the choice.
        let (word, [second, bit, counted, any, choice]) = (now(first.word), std::array::from_fn(|i| own + 1 + i));
        let back = |from: usize, value: usize| (from - value) as u64;
        out.record(width, EXTRACT, [back(second, now(first.ballot)), 1].into_iter());
        for (i, value) in values(body, at) {
            numbers[i] = back(bit, now(value));
        }
        numbers[UNARY] = back(bit, second);
        out.record(width, CALL, numbers.iter().copied());
        out.record(width, BINARY, [back(counted, bit), back(counted, base + 1), ADDS].into_iter());
        out.record(width, COMPARE, [back(any, word), back(any, base), NOT_EQUAL].into_iter());
        out.record(width, SELECT, [back(choice, own), back(choice, counted), back(choice, any)].into_iter());
    }
    if let Some((width_within, records)) = &body.attached {
        let mut within = Written::default();
        for record in records {
            numbers.clear();
            numbers.extend_from_slice(record);
            // (The first of the steps is not counted there.)
            numbers[0] += (MORE * firsts.partition_point(|first| first.at as u64 <= numbers[0])) as u64;
            within.record(*width_within, 11, numbers.iter().copied());
        }
        out.block(width, ATTACHED, *width_within, within.end(*width_within).into_iter());
    }
    Ok(out.end(width))
}

#[cfg(test)]
mod tests {
    use super::super::super::pipelines::tests::compiled;
    use super::super::super::testgpu::{Gpu, committed};
    use super::super::tests::code_of;
    use super::*;
    use windows::Win32::Graphics::Direct3D12::*;

    /// Goes through the values of a wave, one after the other, by the first lane that is left. `LEFT` says which bit of the ballot is that.
    const LANES: &str = "RWByteAddressBuffer to : register(u0);
        [RootSignature(\"UAV(u0)\")] [WaveSize(64)] [numthreads(64, 1, 1)] void main() {
            uint lane = WaveGetLaneIndex(), own = 7 + lane * 3, got = 0; bool done = false;
            [loop] for (uint n = 0; n < 70 && WaveActiveAnyTrue(!done); ++n) {
                uint4 left = WaveActiveBallot(!done);
                uint v = WaveReadLaneAt(own, LEFT);
                if (!done && v == own) { got = v + n * 1000; done = true; }
            }
            to.Store(4 * lane, got);
        }";

    fn lanes(left: &str) -> Option<Vec<u8>> {
        compiled("cs_6_6", &LANES.replace("LEFT", left))
    }

    fn open(container: &[u8]) -> usize {
        firsts(&read(code_of(container), None).unwrap()).len()
    }

    #[test]
    fn both_words_of_a_ballot_are_looked_at() {
        let Some(program) = lanes("firstbitlow(left.x)") else { return };
        assert!(concern(&program));
        assert_eq!(open(&program), 1);
        let new = all_whole(&program).unwrap().expect("another form");
        assert_eq!((open(&new), all_whole(&new).unwrap().is_none()), (0, true));
        let codes = |p: &[u8]| read(code_of(p), None).unwrap().body.steps.iter().map(|s| s.code).collect::<Vec<_>>();
        let (at, mut left) = (firsts(&read(code_of(&program), None).unwrap())[0].at, codes(&new));
        assert_eq!(left.drain(at + 1..at + 1 + MORE).collect::<Vec<_>>(), [EXTRACT, CALL, BINARY, COMPARE, SELECT]);
        assert_eq!(left, codes(&program));
        // One that looks at both already stays, and one without waves is not even read.
        let both = lanes("(left.x != 0 ? firstbitlow(left.x) : 32 + firstbitlow(left.y))").unwrap();
        assert!(all_whole(&both).unwrap().is_none());
        let none = compiled("ps_6_6", "float4 main(float4 at : SV_Position) : SV_Target { return at; }").unwrap();
        assert!(!concern(&none) && !concern(b"DXBC"));
    }

    /// On the card: every lane of 64 gets its own value.
    #[test]
    fn every_lane_of_64_is_come_to() {
        let (Some(program), Some(gpu)) = (lanes("firstbitlow(left.x)"), Gpu::get()) else { return };
        let mut can = D3D12_FEATURE_DATA_D3D12_OPTIONS1::default();
        // SAFETY: a plain query; plain creations; the list runs to its end before anything goes.
        unsafe {
            gpu.device.CheckFeatureSupport(D3D12_FEATURE_D3D12_OPTIONS1, (&raw mut can).cast(), size_of_val(&can) as u32).unwrap();
            if can.WaveLaneCountMax < 64 {
                return;
            }
            let run = |code: &[u8]| {
                let to = committed(&gpu.device, D3D12_HEAP_TYPE_DEFAULT, 256, D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS);
                let signature: ID3D12RootSignature = gpu.device.CreateRootSignature(0, &program).unwrap();
                let desc = D3D12_COMPUTE_PIPELINE_STATE_DESC {
                    pRootSignature: std::mem::transmute_copy(&signature),
                    CS: D3D12_SHADER_BYTECODE { pShaderBytecode: code.as_ptr().cast(), BytecodeLength: code.len() },
                    ..Default::default()
                };
                let pipeline: ID3D12PipelineState = gpu.device.CreateComputePipelineState(&desc).unwrap();
                gpu.run(|l| {
                    l.SetComputeRootSignature(&signature);
                    l.SetPipelineState(&pipeline);
                    l.SetComputeRootUnorderedAccessView(0, to.GetGPUVirtualAddress());
                    l.Dispatch(1, 1, 1);
                });
                let back = gpu.read_buffer(&to, 0, 256);
                std::array::from_fn::<u32, 64, _>(|i| u32::from_le_bytes(back[4 * i..][..4].try_into().unwrap()))
            };
            let right: [u32; 64] = std::array::from_fn(|lane| 7 + 3 * lane as u32 + 1000 * lane as u32);
            let before = run(&program);
            println!("without: {} of 64 lanes get theirs in turn", before.iter().zip(&right).filter(|(a, b)| a == b).count());
            assert_eq!(before[..32], right[..32]);
            assert_eq!(run(&all_whole(&program).unwrap().expect("another form")), right);
        }
    }

    /// A fault in somebody's file brings a reason or another program with a fault, and nothing worse.
    #[test]
    fn a_damaged_program_harms_nobody() {
        let Some(program) = lanes("firstbitlow(left.x)") else { return };
        let (mut refused, mut n) = (0, 0x9e37_79b9_7f4a_7c15_u64);
        for i in 0..600 {
            n ^= n << 13;
            n ^= n >> 7;
            n ^= n << 17;
            let mut code = program.clone();
            let at = n as usize % code.len();
            match i % 3 {
                0 => code.truncate(at),
                1 => code[at] ^= 1 << (n >> 40 & 7),
                _ => code[at..].iter_mut().take(4).for_each(|b| *b = (n >> 48) as u8),
            }
            refused += u32::from(whole(Cow::Borrowed(&code)).1.is_err());
        }
        assert!(refused > 100, "{refused}");
    }

    /// Over the game's own: `HUSTLER_TEST_PROGRAMS`, a folder with programs, `*.dxil`. What comes out goes into the folder `HUSTLER_TEST_MADE`, if there is
    /// one, for Microsoft's validator.
    #[test]
    #[ignore = "needs a folder of the pack's programs"]
    fn every_program_of_a_folder_looks_at_both() {
        let folder = std::path::PathBuf::from(std::env::var_os("HUSTLER_TEST_PROGRAMS").expect("a folder"));
        let made = std::env::var_os("HUSTLER_TEST_MADE").map(std::path::PathBuf::from);
        let (mut seen, mut new) = (0, 0);
        for file in std::fs::read_dir(folder).unwrap().map(|f| f.unwrap().path()).filter(|f| f.extension().is_some_and(|e| e == "dxil")) {
            let name = file.file_name().unwrap().to_string_lossy().into_owned();
            let code = std::fs::read(&file).unwrap();
            seen += 1;
            let before = open(&code);
            let out = all_whole(&code).unwrap_or_else(|why| panic!("{name}: {why}"));
            assert_eq!(out.is_some(), before > 0, "{name}");
            if let Some(out) = out {
                new += 1;
                assert_eq!(open(&out), 0, "{name}");
                made.iter().for_each(|made| std::fs::write(made.join(&name), &out).unwrap());
            }
        }
        println!("{seen} programs, {new} have another form");
        assert!(new > 0);
    }
}
