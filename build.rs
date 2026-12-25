use std::{env, process::Command};
fn main() {
    println!("cargo:rerun-if-changed=src/platform/native.c");
    println!("cargo:rerun-if-env-changed=QNX_TARGET");
    if env::var("TARGET").unwrap() != "x86_64-pc-nto-qnx800" {
        return;
    }
    let obj = format!("{}/native.o", env::var("OUT_DIR").unwrap());
    assert!(
        Command::new("qcc")
            .args([
                "-Vgcc_ntox86_64",
                "-Wall",
                "-Wextra",
                "-Werror",
                "-Os",
                "-c",
                "src/platform/native.c",
                "-o",
                &obj
            ])
            .status()
            .unwrap()
            .success()
    );
    println!("cargo:rustc-link-arg={obj}");
    println!("cargo:rustc-link-lib=socket");
}
