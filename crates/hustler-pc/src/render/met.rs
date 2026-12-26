//! What the engine creates on this PC that no list has (`docs/PC_RENDER.md`, "Pipelines before play").
//!
//! The renderer comes with a list of the pipelines the game was ever seen to create, and with the PC programs they are made of. An update of the
//! game, or a corner of it nobody has been to, may bring others. Pipelines are then written into a list of this PC's own, which the step that
//! compiles before play reads too ([`super::prepare`]); a program the pack lacks is kept as the engine has it, for whoever makes the pack.
//!
//! With `LARP_PC_RENDER_KEEP_PROGRAMS=1` every program is kept so, in a file of its own: what `make-pack` needs to make some of them anew out of the
//! player's own game. With `LARP_PC_RENDER_KEEP_QUIT=<n>` as well the run is only for that: once there are n of them and no new one comes, the game ends.
use std::collections::HashSet;
use std::fs::{File, OpenOptions};
use std::io::{Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use windows::Win32::System::Threading::{GetCurrentThread, SetThreadPriority, THREAD_PRIORITY_BELOW_NORMAL};

use super::ahead::name_of;
use super::compiled::Name;
use super::created;
use super::pack::Pack;

/// This PC's own list, and the programs: behind a tag of eight bytes each one behind its length.
pub(super) const PIPELINES: &str = "created.bin";
const PROGRAMS: &str = "programs-wanted.bin";
/// All of them, if they are asked for.
const EVERY: &str = "created-shaders.bin";
const PROGRAMS_TAG: &[u8; 8] = b"VICPSHD1";
/// How often what is new is looked through.
const OFTEN: Duration = Duration::from_secs(2);

/// A program's stage, by its number ([`created`]), its hash and its code as the engine has it.
type Wanted = (u8, u64, Vec<u8>);

pub(super) struct Met {
    pack: Arc<Pack>,
    new: Mutex<Vec<Arc<[u8]>>>,
    /// Programs the pack does not have: which, and those not written down yet.
    without: Mutex<(HashSet<(u8, u64)>, Vec<Wanted>)>,
    /// Every program, if they are to be kept: which, and those not written down yet.
    every: Option<Mutex<(HashSet<u64>, Vec<(u64, Vec<u8>)>)>>,
    /// With so many of them the run has done what it is for.
    enough: Option<usize>,
    /// Pipelines the engine created; those no list had.
    created: AtomicU64,
    unheard: AtomicU64,
}

impl Met {
    pub(super) fn new(pack: Arc<Pack>) -> Met {
        Met { pack, new: Mutex::default(), without: Mutex::default(), every: None, enough: None, created: AtomicU64::new(0), unheard: AtomicU64::new(0) }
    }

    /// With every program kept, if the player asks for that.
    pub(super) fn as_asked(mut self) -> Met {
        self.every = std::env::var("LARP_PC_RENDER_KEEP_PROGRAMS").is_ok_and(|v| v.trim() == "1").then(Mutex::default);
        self.enough = std::env::var("LARP_PC_RENDER_KEEP_QUIT").ok().and_then(|v| v.trim().parse().ok());
        self
    }

    /// The engine created a pipeline. `words`: as it is written down ([`created`]).
    pub(super) fn pipeline(&self, words: &Arc<[u8]>) {
        self.created.fetch_add(1, Relaxed);
        self.new.lock().unwrap_or_else(PoisonError::into_inner).push(words.clone());
    }

    /// One with this program.
    pub(super) fn program(&self, stage: u8, hash: u64, code: &[u8]) {
        if let Some(every) = &self.every {
            let mut e = every.lock().unwrap_or_else(PoisonError::into_inner);
            if e.0.insert(hash) {
                e.1.push((hash, code.to_vec()));
            }
        }
        if let Some(s) = created::stage(stage).filter(|&s| self.pack.has(hash, s)) {
            return self.pack.met(hash, s, code);
        }
        let mut w = self.without.lock().unwrap_or_else(PoisonError::into_inner);
        if w.0.insert((stage, hash)) {
            tracing::info!("PC renderer: the pack does not have program {hash:016x} (stage {stage}), which the engine makes a pipeline of");
            w.1.push((stage, hash, code.to_vec()));
        }
    }

    /// Writes down what is new, into `folder`, until the process ends. `lists`: those there are, with this PC's own.
    pub(super) fn work(&self, folder: &Path, lists: &[PathBuf]) {
        // SAFETY: a plain call on the thread itself.
        let _ = unsafe { SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_BELOW_NORMAL) };
        match Book::open(folder, lists) {
            Ok(mut book) => loop {
                self.look(&mut book);
                std::thread::sleep(OFTEN);
            },
            Err(why) => {
                tracing::warn!(why, "PC renderer: pipelines of this PC's own are not written down");
                loop {
                    self.new.lock().unwrap_or_else(PoisonError::into_inner).clear();
                    std::thread::sleep(OFTEN);
                }
            }
        }
    }

    fn look(&self, book: &mut Book) {
        let new = std::mem::take(&mut *self.new.lock().unwrap_or_else(PoisonError::into_inner));
        let unheard = new.iter().filter(|words| book.pipeline(words)).count();
        self.unheard.fetch_add(unheard as u64, Relaxed);
        let programs = std::mem::take(&mut self.without.lock().unwrap_or_else(PoisonError::into_inner).1);
        book.programs.add(&programs.into_iter().map(|(_, hash, code)| (hash, code)).collect::<Vec<_>>());
        if let Some(every) = &self.every {
            let new = std::mem::take(&mut every.lock().unwrap_or_else(PoisonError::into_inner).1);
            if book.every.add(&new) {
                tracing::info!("PC renderer: {} of the game's own programs are kept in {}", book.every.known.len(), book.every.path.display());
            } else if self.enough.is_some_and(|n| book.every.known.len() >= n) {
                crate::system::end("the game's own programs are kept, and the run was for nothing else (LARP_PC_RENDER_KEEP_QUIT)");
            }
        }
    }

    pub(super) fn line(&self) -> String {
        let without = self.without.lock().unwrap_or_else(PoisonError::into_inner).0.len();
        format!("{} pipelines created, {} of them in no list so far, {without} programs not in the pack", self.created.load(Relaxed), self.unheard.load(Relaxed))
    }
}

/// The files, and what stands in them.
struct Book {
    pipelines: File,
    known: HashSet<Name>,
    programs: Shelf,
    every: Shelf,
}

/// A file of programs. (There is none before there is a program to write.)
struct Shelf {
    path: PathBuf,
    known: HashSet<u64>,
    open: Option<File>,
}

impl Shelf {
    fn new(path: PathBuf) -> Shelf {
        Shelf { path, known: HashSet::new(), open: None }
    }

    /// Writes down those of `new` it does not have. Whether there were any.
    fn add(&mut self, new: &[(u64, Vec<u8>)]) -> bool {
        if new.is_empty() {
            return false;
        }
        self.write(new).unwrap_or_else(|e| {
            tracing::warn!("PC renderer: {}: {e}", self.path.display());
            false
        })
    }

    fn write(&mut self, new: &[(u64, Vec<u8>)]) -> std::io::Result<bool> {
        if self.open.is_none() {
            // (A run that was killed may have left the last one short: it is written over.)
            let have = programs(&self.path);
            let whole = if have.is_empty() { 0 } else { 8 + have.iter().map(|c| 4 + c.len() as u64).sum::<u64>() };
            let mut file = OpenOptions::new().write(true).create(true).truncate(false).open(&self.path)?;
            file.set_len(whole)?;
            file.seek(SeekFrom::End(0))?;
            if whole == 0 {
                file.write_all(PROGRAMS_TAG)?;
            }
            self.known.extend(have.iter().map(|c| created::hash(c)));
            self.open = Some(file);
        }
        let mut out = Vec::new();
        for (hash, code) in new {
            if self.known.insert(*hash) {
                out.extend((code.len() as u32).to_le_bytes());
                out.extend(code);
            }
        }
        if let Some(file) = self.open.as_mut().filter(|_| !out.is_empty()) {
            file.write_all(&out)?;
        }
        Ok(!out.is_empty())
    }
}

impl Book {
    fn open(folder: &Path, lists: &[PathBuf]) -> Result<Book, String> {
        let path = folder.join(PIPELINES);
        let of = |e: std::io::Error| format!("{}: {e}", path.display());
        std::fs::create_dir_all(folder).map_err(of)?;
        let mut known = HashSet::new();
        for list in lists.iter().filter(|l| **l != path && l.exists()) {
            known.extend(created::pipelines(list)?.iter().map(|p| name_of(p, false)));
        }
        let mut pipelines = OpenOptions::new().write(true).create(true).truncate(false).open(&path).map_err(of)?;
        let have = std::fs::read(&path).map_err(of)?;
        // (A list that is none, or the last of it cut short, is written over.)
        let whole = created::list(&have).map_or(0, |(all, whole)| {
            known.extend(all.iter().map(|p| name_of(p, false)));
            whole
        });
        pipelines.set_len(whole as u64).and_then(|()| pipelines.seek(SeekFrom::End(0))).map_err(of)?;
        if whole == 0 {
            pipelines.write_all(created::TAG).map_err(of)?;
        }
        Ok(Book { pipelines, known, programs: Shelf::new(folder.join(PROGRAMS)), every: Shelf::new(folder.join(EVERY)) })
    }

    /// Whether it is in no list. Then it is in this one from now on.
    fn pipeline(&mut self, words: &[u8]) -> bool {
        let Ok(of) = created::pipeline(words) else { return false };
        if !self.known.insert(name_of(&of, false)) {
            return false;
        }
        let mut record = (words.len() as u32).to_le_bytes().to_vec();
        record.extend(words);
        // (Not written: the next run meets it anew.)
        let _ = self.pipelines.write_all(&record);
        true
    }
}

/// The programs a file has.
fn programs(path: &Path) -> Vec<Vec<u8>> {
    let have = std::fs::read(path).unwrap_or_default();
    let Some(mut rest) = have.strip_prefix(PROGRAMS_TAG) else { return Vec::new() };
    let mut all = Vec::new();
    while let Some((len, behind)) = rest.split_first_chunk::<4>()
        && let Some((code, more)) = behind.split_at_checked(u32::from_le_bytes(*len) as usize)
    {
        all.push(code.to_vec());
        rest = more;
    }
    all
}

#[cfg(test)]
mod tests {
    use super::super::compiled::tests::folder;
    use super::super::pack::tests::pack;
    use super::*;

    fn compute(hash: u64) -> Arc<[u8]> {
        let mut words = vec![1, 5];
        words.extend(hash.to_le_bytes());
        words.push(0);
        words.into()
    }

    #[test]
    fn only_what_no_list_has_is_written_down() {
        let folder = folder("met");
        std::fs::create_dir_all(&folder).unwrap();
        // One the renderer came with.
        let came = folder.join("came.pipelines");
        let mut list = created::TAG.to_vec();
        list.extend((compute(1).len() as u32).to_le_bytes());
        list.extend(&*compute(1));
        std::fs::write(&came, &list).unwrap();
        let own = folder.join(PIPELINES);
        let lists = [came, own.clone(), folder.join("there is none")];
        let hashes = || created::pipelines(&own).unwrap().iter().map(|p| p.compute.unwrap()).collect::<Vec<_>>();
        let there = Arc::new(pack("met", &[(7, 3, 0, Vec::new(), Vec::new())]));
        let run = |of: &[u64], code: &[(u8, u64, &[u8])]| {
            let met = Met::new(there.clone());
            let mut book = Book::open(&folder, &lists).unwrap();
            for &hash in of {
                met.pipeline(&compute(hash));
                met.look(&mut book);
            }
            code.iter().for_each(|(stage, hash, code)| met.program(*stage, *hash, code));
            met.look(&mut book);
            met.line()
        };
        let line = run(&[1, 2, 3, 2], &[]);
        assert!(line.starts_with("4 pipelines created, 2 of them in no list so far, 0 programs"), "{line}");
        assert_eq!(hashes(), [2, 3]);
        // The next run ended in the middle of a record.
        let have = std::fs::read(&own).unwrap();
        std::fs::write(&own, &have[..have.len() - 1]).unwrap();
        // The pack has compute program 7, and none like these: each is kept once, in all runs.
        let (a, b) = (created::hash(b"one"), created::hash(b"another"));
        let line = run(&[2, 3, 4], &[(5, 7, b"has it"), (5, a, b"one"), (5, a, b"one"), (0, b, b"another")]);
        assert!(line.starts_with("3 pipelines created, 2 of them in no list so far, 2 programs"), "{line}");
        assert_eq!(hashes(), [2, 3, 4]);
        run(&[], &[(5, a, b"one")]);
        assert_eq!(programs(&folder.join(PROGRAMS)), [b"one".to_vec(), b"another".to_vec()]);
        // All of them, if asked for; the one before was cut short.
        let every = folder.join(EVERY);
        for last in [b"one", b"two"] {
            let mut met = Met::new(there.clone());
            met.every = Some(Mutex::default());
            let mut book = Book::open(&folder, &lists).unwrap();
            [(5, created::hash(b"has it"), &b"has it"[..]), (5, created::hash(last), &last[..]), (0, created::hash(b"has it"), &b"has it"[..])].iter().for_each(|(s, h, c)| met.program(*s, *h, c));
            met.look(&mut book);
            drop(book);
            let have = std::fs::read(&every).unwrap();
            assert_eq!(programs(&every), [b"has it".to_vec(), last.to_vec()]);
            std::fs::write(&every, &have[..have.len() - 1]).unwrap();
        }
        // Something else under its name.
        std::fs::write(&own, b"something else").unwrap();
        run(&[5], &[]);
        assert_eq!(hashes(), [5]);
    }
}
