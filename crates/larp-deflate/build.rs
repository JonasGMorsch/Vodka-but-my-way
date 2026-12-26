//! Builds libdeflate's decompression (Eric Biggers, MIT; its COPYING beside its sources) from the source folder
//! `LARP_DEFLATE_SRC` names, by default `third-party/libdeflate-1.27` of this workspace: the DEFLATE
//! and zlib decompressors, Adler-32, its utilities and its processors' feature detection (x86 and ARM; the fast paths
//! are chosen at run time, so one binary suits every processor). No compression, no gzip, no CRC-32.

use std::path::PathBuf;

fn main() {
    let root = std::env::var_os("LARP_DEFLATE_SRC").map(PathBuf::from).unwrap_or_else(|| {
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..").join("third-party").join("libdeflate-1.27")
    });
    println!("cargo:rerun-if-env-changed=LARP_DEFLATE_SRC");
    println!("cargo:rerun-if-changed={}", root.display());
    if !root.join("libdeflate.h").exists() {
        panic!("libdeflate: no sources at {} (set LARP_DEFLATE_SRC)", root.display());
    }
    let lib = root.join("lib");
    // The library is written for gcc and clang. On the title's own streams clang-cl's build takes 2-4% less time
    // than cl.exe's alone on a core, 12% less beside a busy hyperthread (Haswell, 542 streams). As in `larp-opus`:
    // release only, the environment's choice of compiler first, cl.exe where there is no clang-cl.
    let var = |name: &str| std::env::var(name).ok();
    let clang = var("PROFILE").as_deref() == Some("release")
        && var("TARGET").as_deref() == Some("x86_64-pc-windows-msvc")
        && var("HOST") == var("TARGET")
        && std::process::Command::new("clang-cl.exe").arg("--version").output().is_ok_and(|o| o.status.success());
    println!("cargo:rerun-if-env-changed=PATH");
    if !clang && var("PROFILE").as_deref() == Some("release") && cfg!(windows) {
        println!("cargo:warning=no clang-cl.exe on PATH: libdeflate is built with the default compiler (slower)");
    }
    cc::Build::new()
        .prefer_clang_cl_over_msvc(clang)
        .include(&root)
        // (Its atomics, `stdatomic.h`, need C11: `/std:c11` under MSVC.)
        .std("c11")
        .files([
            lib.join("utils.c"),
            lib.join("x86").join("cpu_features.c"),
            lib.join("arm").join("cpu_features.c"),
            lib.join("deflate_decompress.c"),
            lib.join("zlib_decompress.c"),
            lib.join("adler32.c"),
        ])
        .warnings(false)
        .opt_level(2)
        .compile("larp_deflate");
}
