//! Compile c/mathlib.c into a static library with the system C compiler.
//! (Real projects usually use the `cc` crate; this keeps us std-only.)
use std::{env, path::PathBuf, process::Command};

fn main() {
    let out = PathBuf::from(env::var("OUT_DIR").unwrap());
    let cc = env::var("CC").unwrap_or_else(|_| "cc".into());
    let obj = out.join("mathlib.o");
    let ok = Command::new(&cc)
        .args([
            "-c",
            "-O2",
            "-fPIC",
            "-Wall",
            "-Werror",
            "c/mathlib.c",
            "-o",
        ])
        .arg(&obj)
        .status()
        .expect("failed to run the C compiler")
        .success();
    assert!(ok, "C compile failed");
    let lib = out.join("libmathlib.a");
    let ok = Command::new("ar").arg("rcs").arg(&lib).arg(&obj).status();
    assert!(ok.expect("failed to run ar").success(), "ar failed");
    println!("cargo:rustc-link-search=native={}", out.display());
    println!("cargo:rustc-link-lib=static=mathlib");
    println!("cargo:rerun-if-changed=c/mathlib.c");
}
