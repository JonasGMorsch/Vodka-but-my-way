// Included by the build scripts of `larp-opus` and `larp-deflate`: which compiler makes the C parts of a release build on Windows.
//
// clang-cl, found on PATH or where LLVM's installer puts it. Without it the build STOPS. It used to go on with cl.exe and one line of warning that nobody
// reads: the program worked, was slower, and people blamed the code. `VODKA_SLOW_C=1` goes on all the same (for a machine that only checks whether it builds,
// or for the tools that make shader files, where these parts do not matter). An explicit `CC` is the builder's own choice and stays.
fn clang_or_stop(what: &str) -> bool {
    let var = |name: &str| std::env::var(name).ok();
    for name in ["PATH", "VODKA_CLANG_DIR", "VODKA_SLOW_C", "CC"] {
        println!("cargo:rerun-if-env-changed={name}");
    }
    let native = var("TARGET").as_deref() == Some("x86_64-pc-windows-msvc") && var("HOST") == var("TARGET");
    if !native || var("PROFILE").as_deref() != Some("release") {
        return false;
    }
    let runs = || std::process::Command::new("clang-cl.exe").arg("--version").output().is_ok_and(|o| o.status.success());
    if runs() {
        return true;
    }
    // Installed, but this window was open before, or the installer was not asked to change PATH.
    // (`VODKA_CLANG_DIR`: the folder of clang-cl.exe, if it is somewhere else.)
    let folder = match var("VODKA_CLANG_DIR") {
        Some(folder) => std::path::PathBuf::from(folder),
        None => std::path::Path::new(&var("ProgramFiles").unwrap_or_else(|| r"C:\Program Files".to_owned())).join("LLVM").join("bin"),
    };
    if folder.join("clang-cl.exe").exists() {
        // SAFETY: a build script's only thread, before anything else runs.
        unsafe { std::env::set_var("PATH", format!("{};{}", folder.display(), var("PATH").unwrap_or_default())) };
        if runs() {
            return true;
        }
    }
    if var("VODKA_SLOW_C").as_deref() == Some("1") || var("CC").is_some() {
        println!("cargo:warning={what} is built WITHOUT clang (VODKA_SLOW_C or CC is set): slower than the builds our numbers come from");
        return false;
    }
    panic!(
        "\n\nclang is missing, and {what} would be built with the slower compiler.\n\
         Get it with:   winget install LLVM.LLVM      (or: play\\build.ps1, which offers it)\n\
         then build again. Agents: ask the person, install it, do not go around it.\n\n"
    );
}
