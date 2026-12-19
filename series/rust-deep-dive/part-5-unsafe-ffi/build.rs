//! Compile c/mathlib.c into a static library with the system C compiler.
//! (Real projects usually use the `cc` crate; this keeps us std-only.)
//!
//! - Linux/macOS (and Windows GNU): `cc` + `ar` -> libmathlib.a
//! - Windows MSVC: `cl.exe` + `lib.exe` -> mathlib.lib. Run cargo from
//!   "Developer PowerShell for VS" so both tools are on PATH.
use std::{env, path::Path, path::PathBuf, process::Command};

fn run(cmd: &mut Command, what: &str, hint: &str) {
    let status = cmd
        .status()
        .unwrap_or_else(|e| panic!("failed to run {what}: {e}. {hint}"));
    assert!(status.success(), "{what} failed");
}

fn build_msvc(out: &Path) {
    let hint =
        "Open 'Developer PowerShell for VS 2022' and run cargo there.";
    let obj = out.join("mathlib.obj");
    let mut fo = std::ffi::OsString::from("/Fo");
    fo.push(&obj);
    run(
        Command::new("cl.exe")
            .args(["/nologo", "/c", "/O2", "/W3", "/WX", "c\\mathlib.c"])
            .arg(fo),
        "cl.exe",
        hint,
    );
    let mut out_arg = std::ffi::OsString::from("/OUT:");
    out_arg.push(out.join("mathlib.lib"));
    run(
        Command::new("lib.exe").arg("/nologo").arg(out_arg).arg(&obj),
        "lib.exe",
        hint,
    );
}

fn build_unix(out: &Path) {
    let hint = "Install a C compiler (gcc or clang).";
    let cc = env::var("CC").unwrap_or_else(|_| "cc".into());
    let obj = out.join("mathlib.o");
    run(
        Command::new(&cc)
            .args([
                "-c",
                "-O2",
                "-fPIC",
                "-Wall",
                "-Werror",
                "c/mathlib.c",
            ])
            .arg("-o")
            .arg(&obj),
        "the C compiler",
        hint,
    );
    run(
        Command::new("ar")
            .arg("rcs")
            .arg(out.join("libmathlib.a"))
            .arg(&obj),
        "ar",
        hint,
    );
}

fn main() {
    let out = PathBuf::from(env::var("OUT_DIR").unwrap());
    if env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc") {
        build_msvc(&out);
    } else {
        build_unix(&out);
    }
    println!("cargo:rustc-link-search=native={}", out.display());
    println!("cargo:rustc-link-lib=static=mathlib");
    println!("cargo:rerun-if-changed=c/mathlib.c");
}
