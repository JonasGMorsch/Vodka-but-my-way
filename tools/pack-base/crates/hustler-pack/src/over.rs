//! A pack with some of its programs made anew: `make-pack --over <render.pack> --choice <list> <created-shaders.bin> <new render.pack>`.
//!
//! Which of two translations of a program is the faster one on a kind of card was measured, program by program. The list says of which programs it is
//! ours: a line `<hash> <stage>` is one program, `* <stage>` all of that stage, and with a `-` in front the pack's own stays; the last line that
//! names a program counts. (The stages are the pack's: 0 a pixel program with the quad mask, 1 vertex, 2 pixel, 3 compute, 4 mesh.) Words behind
//! the stage: `still` makes ours without the noise a model fades by ([`larp_shader::emit::with_still_fade`]), `exact` makes
//! it without the faster arithmetic of `LARP_AMD_FAST_FP=1` ([`larp_shader::emit::with_exact_products`]), and a line with `rdna2`,
//! `rdna3` or `rdna4` is there for the RX 6000, RX 7000 or RX 9000 cards only (`--card rdna2`, `--card rdna3`, `--card rdna4`). A program that is not in the file of the game's, or cannot be translated, stays the pack's as well.
//! Those that stay get two things: they ask whether the heap has a view before they look for it ([`Base::limited`]), and those that draw look at a whole
//! ballot where waves have 64 lanes ([`ballots`]).
use std::borrow::Cow;
use std::collections::BTreeMap;
use std::fs::File;
use std::io::{BufReader, BufWriter, Read, Seek, SeekFrom, Write};
use std::path::Path;

use hustler_pc::render::rows::{ballots, view_numbers};
use larp_shader::emit;

use super::{Key, Made};

pub(super) const HEAD: usize = 16;
pub(super) const ROW: usize = 56;

#[derive(Default)]
pub(super) struct Choice {
    lines: Vec<Line>,
}

struct Line {
    ours: bool,
    /// None: every program of the stage.
    hash: Option<u64>,
    stage: u8,
    still: bool,
    exact: bool,
}

impl Choice {
    /// `card`: as `--card` says it.
    pub(super) fn parse(text: &str, card: &str) -> Result<Choice, String> {
        let mut lines = Vec::new();
        for (n, line) in text.lines().enumerate() {
            let line = line.split('#').next().unwrap_or_default().trim();
            if line.is_empty() {
                continue;
            }
            let bad = || format!("line {} of the list: `{line}`", n + 1);
            let (ours, rest) = line.strip_prefix('-').map_or((true, line), |rest| (false, rest));
            let mut words = rest.split_whitespace();
            let (Some(hash), Some(stage)) = (words.next(), words.next()) else { return Err(bad()) };
            let (mut still, mut exact, mut here) = (false, false, true);
            for word in words {
                match word {
                    "still" => still = true,
                    "exact" => exact = true,
                    "rdna2" | "rdna3" | "rdna4" => here = word == card,
                    _ => return Err(bad()),
                }
            }
            let hash = if hash == "*" { None } else { Some(u64::from_str_radix(hash, 16).map_err(|_| bad())?) };
            let line = Line { ours, hash, stage: stage.parse().ok().filter(|s| *s < 5).ok_or_else(bad)?, still, exact };
            if here {
                lines.push(line);
            }
        }
        Ok(Choice { lines })
    }

    /// Whether it is ours.
    pub(super) fn ours(&self, hash: u64, stage: u8) -> bool {
        self.line(hash, stage).is_some_and(|l| l.ours)
    }

    /// Whether ours changes models at once.
    pub(super) fn still(&self, hash: u64, stage: u8) -> bool {
        self.line(hash, stage).is_some_and(|l| l.still)
    }

    /// Whether ours goes without the faster arithmetic.
    pub(super) fn exact(&self, hash: u64, stage: u8) -> bool {
        self.line(hash, stage).is_some_and(|l| l.exact)
    }

    fn line(&self, hash: u64, stage: u8) -> Option<&Line> {
        self.lines.iter().rev().find(|l| l.stage == stage && l.hash.is_none_or(|h| h == hash))
    }
}

/// Whether the programs that stay look at both words of a ballot: where the card's waves may have 64 lanes. `LARP_BOTH_BALLOT_WORDS=0`: they do not.
fn whole_ballots() -> bool {
    emit::host_max_wave() > 32 && !std::env::var("LARP_BOTH_BALLOT_WORDS").is_ok_and(|v| v.trim() == "0")
}

/// The pack that is there: its rows by their keys.
pub(super) struct Base {
    file: BufReader<File>,
    rows: BTreeMap<Key, [u8; ROW]>,
    /// It is made for an RX 9000 ([`view_numbers`]).
    rx_9000: bool,
}

fn word(row: &[u8], at: usize) -> u32 {
    u32::from_le_bytes(row[at..at + 4].try_into().expect("four"))
}

/// The bytes of a row's program with its binding data.
fn size(row: &[u8; ROW]) -> u64 {
    u64::from(word(row, 12)) + u64::from(word(row, 48))
}

impl Base {
    pub(super) fn open(path: &Path) -> Result<Base, String> {
        let of = |e: std::io::Error| format!("{}: {e}", path.display());
        let file = File::open(path).map_err(of)?;
        let whole = file.metadata().map_err(of)?.len();
        let mut file = BufReader::new(file);
        let mut head = [0; HEAD];
        file.read_exact(&mut head).map_err(of)?;
        if !head.starts_with(b"HUSTLER2") {
            return Err(format!("{}: no pack", path.display()));
        }
        let mut rows = BTreeMap::new();
        for _ in 0..word(&head, 8) {
            let mut row = [0; ROW];
            file.read_exact(&mut row).map_err(of)?;
            let at = u64::from_le_bytes(row[16..24].try_into().expect("eight"));
            if at.checked_add(size(&row)).is_none_or(|end| end > whole) {
                return Err(format!("{}: it is cut short", path.display()));
            }
            rows.insert((u64::from_le_bytes(row[..8].try_into().expect("eight")), row[8], row[9]), row);
        }
        Ok(Base { file, rows, rx_9000: false })
    }

    pub(super) fn for_rx_9000(self, rx_9000: bool) -> Base {
        Base { rx_9000, ..self }
    }

    /// Those of its programs that stay (not `another`) and look for views at any number they read somewhere, in a form that asks first whether the heap
    /// has so many ([`view_numbers`]): what a card does with a number behind the heap's end has lost us RX 7900 XT cards.
    /// And those that draw with a ballot of a wave look at all of it ([`ballots`]). (Those that compute do so in groups of 32, which one word is enough for.)
    fn limited(&mut self, another: impl Fn(&Key) -> bool) -> std::io::Result<BTreeMap<Key, Made>> {
        let (mut out, mut asking, mut whole, mut failed, both) = (BTreeMap::new(), 0, 0, 0, whole_ballots());
        for (key, row) in self.rows.iter().filter(|(key, _)| !another(key)) {
            self.file.seek(SeekFrom::Start(u64::from_le_bytes(row[16..24].try_into().expect("eight"))))?;
            let mut data = vec![0; size(row) as usize];
            self.file.read_exact(&mut data)?;
            let old = data.split_off(word(row, 48) as usize);
            let mut code = Cow::Borrowed(&old[..]);
            if view_numbers::concern(&code) {
                let (now, came) = view_numbers::limited(code, self.rx_9000);
                asking += usize::from(matches!(now, Cow::Owned(_)));
                code = now;
                if let Err(why) = came {
                    failed += 1;
                    println!("{:016x} {} looks for views at any number: {why}", key.0, key.1);
                }
            }
            if both && key.1 != 3 && ballots::concern(&code) {
                let (now, came) = match ballots::whole(Cow::Borrowed(&code)) {
                    (Cow::Owned(now), came) => (Some(now), came),
                    (_, came) => (None, came),
                };
                whole += usize::from(now.is_some());
                if let Some(now) = now {
                    code = Cow::Owned(now);
                }
                if let Err(why) = came {
                    failed += 1;
                    println!("{:016x} {} looks at half a ballot: {why}", key.0, key.1);
                }
            }
            if let Cow::Owned(code) = code {
                out.insert(*key, Made { data, code, bindings: None });
            }
        }
        println!("{asking} programs that stay ask now whether the heap has the views they look for, {whole} look at a whole ballot; {failed} could not be made to");
        Ok(out)
    }

    /// Writes it to `to` with those of `made` that are chosen and that it has. How many those were, and how many were chosen.
    pub(super) fn write(&mut self, made: &BTreeMap<Key, Made>, choice: &Choice, to: &Path) -> std::io::Result<(usize, usize)> {
        let asking = self.limited(|key| choice.ours(key.0, key.1) && made.contains_key(key))?;
        let ours = |key: &Key| made.get(key).filter(|_| choice.ours(key.0, key.1)).or_else(|| asking.get(key));
        let next = |at: u64| (at + 15) & !15;
        let partial = to.with_extension("partial");
        let mut out = BufWriter::new(File::create(&partial)?);
        out.write_all(b"HUSTLER2")?;
        out.write_all(&(self.rows.len() as u32).to_le_bytes())?;
        out.write_all(&[0; 4])?;
        let mut at = (HEAD + ROW * self.rows.len()) as u64;
        let mut places = Vec::with_capacity(self.rows.len());
        for (key, row) in &self.rows {
            at = next(at);
            let mut row = *row;
            if let Some(m) = ours(key) {
                row = m.row(*key);
            }
            row[16..24].copy_from_slice(&at.to_le_bytes());
            out.write_all(&row)?;
            places.push(at);
            at += size(&row);
        }
        let (mut pos, mut taken) = ((HEAD + ROW * self.rows.len()) as u64, 0);
        for ((key, row), at) in self.rows.iter().zip(places) {
            out.write_all(&[0; 16][..(at - pos) as usize])?;
            pos = at;
            if let Some(m) = ours(key) {
                out.write_all(&m.data)?;
                out.write_all(&m.code)?;
                pos += (m.data.len() + m.code.len()) as u64;
                taken += usize::from(!asking.contains_key(key));
                continue;
            }
            self.file.seek(SeekFrom::Start(u64::from_le_bytes(row[16..24].try_into().expect("eight"))))?;
            pos += std::io::copy(&mut (&mut self.file).take(size(row)), &mut out)?;
        }
        out.flush()?;
        drop(out);
        std::fs::rename(partial, to)?;
        Ok((taken, self.rows.keys().filter(|k| choice.ours(k.0, k.1)).count()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn made(data: &[u8], code: &[u8]) -> Made {
        Made { data: data.to_vec(), code: code.to_vec(), bindings: None }
    }

    #[test]
    fn the_last_line_that_names_a_program_counts() {
        let c = Choice::parse("# drawing\n* 2\n-ab 2 # looks wrong\n\n17 3\n", "amd").unwrap();
        assert!(c.ours(1, 2) && !c.ours(0xab, 2) && c.ours(0x17, 3) && !c.ours(1, 3) && !c.ours(0x17, 4));
        let c = Choice::parse("* 2\nab 2 still\nac 2 still\nac 2\n", "amd").unwrap();
        assert!(c.ours(0xab, 2) && c.still(0xab, 2) && !c.still(0xab, 0) && !c.still(0xac, 2) && !c.still(1, 2));
        let c = Choice::parse("* 2\n* 3 exact\nab 2 exact still\nac 3\n", "amd").unwrap();
        assert!(c.exact(0xab, 2) && c.still(0xab, 2) && !c.exact(1, 2) && c.exact(1, 3) && !c.exact(0xac, 3) && !c.exact(1, 4));
        let list = "ab 3 rdna2\n-* 2\ncd 2 still rdna2\nef 3 rdna3\n17 3 rdna4\n";
        let [others, rdna2, rdna3] = ["amd", "rdna2", "rdna3"].map(|card| Choice::parse(list, card).unwrap());
        assert!(!others.ours(0xab, 3) && !others.ours(0xcd, 2) && rdna2.ours(0xab, 3) && rdna2.ours(0xcd, 2) && rdna2.still(0xcd, 2) && !rdna2.still(0xab, 3));
        assert!([&others, &rdna2, &rdna3].map(|c| c.ours(0xef, 3)) == [false, false, true] && !rdna3.ours(0xab, 3) && !rdna3.ours(0x17, 3));
        assert!(Choice::parse(list, "rdna4").is_ok_and(|c| c.ours(0x17, 3) && !c.ours(0xef, 3)));
        assert!(["ab 2 stil", "ab 2 still 2", "* 5", "xyz 2", "12"].iter().all(|bad| Choice::parse(bad, "amd").is_err()));
    }

    #[test]
    fn only_what_is_chosen_and_there_is_another() {
        let folder = std::env::temp_dir().join(format!("make-pack-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let (first, second) = (folder.join("first.pack"), folder.join("second.pack"));
        let theirs = BTreeMap::from([((1, 2, 0), made(b"d", b"one")), ((2, 2, 0), made(b"", b"two")), ((3, 3, 0), made(b"", b"three"))]);
        super::super::write(&first, &theirs).unwrap();
        let ours = BTreeMap::from([((1, 2, 0), made(b"dd", b"ONE!")), ((3, 3, 0), made(b"", b"THREE")), ((4, 2, 0), made(b"", b"FOUR"))]);
        let took = Base::open(&first).unwrap().write(&ours, &Choice::parse("* 2", "amd").unwrap(), &second).unwrap();
        assert_eq!(took, (1, 2));
        let (bytes, now) = (std::fs::read(&second).unwrap(), Base::open(&second).unwrap());
        let all: Vec<_> = now.rows.values().map(|r| &bytes[u64::from_le_bytes(r[16..24].try_into().unwrap()) as usize..][..size(r) as usize]).collect();
        assert_eq!(all, [&b"ddONE!"[..], b"two", b"three"]);
        std::fs::write(&second, &bytes[..bytes.len() - 1]).unwrap();
        assert!(Base::open(&second).is_err());
        std::fs::remove_dir_all(folder).unwrap();
    }
}
