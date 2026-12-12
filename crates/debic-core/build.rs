use std::env;
use std::path::PathBuf;
use std::process::Command;

fn run(program: &str, args: &[String]) {
    let status = Command::new(program)
        .args(args)
        .status()
        .unwrap_or_else(|error| panic!("failed to start {program}: {error}"));

    if !status.success() {
        panic!("{program} failed with status {status}");
    }
}

fn compiler(variable: &str, fallback: &str) -> String {
    env::var(variable).unwrap_or_else(|_| fallback.to_owned())
}

fn main() {
    println!("cargo:rerun-if-changed=../../native/c/debic_path.c");
    println!("cargo:rerun-if-changed=../../native/c/debic_path.h");
    println!("cargo:rerun-if-changed=../../native/cpp/debic_host.cpp");
    println!("cargo:rerun-if-changed=../../native/cpp/debic_host.h");

    let target = env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    if target != "linux" {
        println!("cargo:warning=Debic's optional C/C++ helpers currently target Linux only");
        return;
    }

    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR is set"));
    let root = manifest_dir.join("../..");
    let out = PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR is set"));

    let c_object = out.join("debic_path.o");
    let cpp_object = out.join("debic_host.o");
    let c_library = out.join("libdebic_path.a");
    let cpp_library = out.join("libdebic_host.a");

    let cc = compiler("CC", "cc");
    run(
        &cc,
        &[
            "-std=c11".into(),
            "-Wall".into(),
            "-Wextra".into(),
            "-Werror".into(),
            "-c".into(),
            root.join("native/c/debic_path.c").display().to_string(),
            "-o".into(),
            c_object.display().to_string(),
        ],
    );

    let cxx = compiler("CXX", "c++");
    run(
        &cxx,
        &[
            "-std=c++17".into(),
            "-Wall".into(),
            "-Wextra".into(),
            "-Werror".into(),
            "-c".into(),
            root.join("native/cpp/debic_host.cpp").display().to_string(),
            "-o".into(),
            cpp_object.display().to_string(),
        ],
    );

    let ar = compiler("AR", "ar");
    run(
        &ar,
        &["crus".into(), c_library.display().to_string(), c_object.display().to_string()],
    );
    run(
        &ar,
        &["crus".into(), cpp_library.display().to_string(), cpp_object.display().to_string()],
    );

    println!("cargo:rustc-link-search=native={}", out.display());
    println!("cargo:rustc-link-lib=static=debic_path");
    println!("cargo:rustc-link-lib=static=debic_host");
    println!("cargo:rustc-link-lib=dylib=stdc++");
}
