use std::process::Command;

fn output(program: &str, args: &[&str]) -> Option<String> {
    let result = Command::new(program).args(args).output().ok()?;
    let value = String::from_utf8(result.stdout).ok()?.trim().to_owned();
    (result.status.success() && !value.is_empty()).then_some(value)
}

fn main() {
    println!("cargo:rerun-if-env-changed=TINYARCADE_VERSION");
    println!("cargo:rerun-if-env-changed=PATH");
    println!("cargo:rerun-if-changed=build.rs");
    if std::path::Path::new(".git").exists() {
        for path in [".git/HEAD", ".git/refs", ".git/packed-refs"] {
            if std::path::Path::new(path).exists() {
                println!("cargo:rerun-if-changed={path}");
            }
        }
    }
    // Pages supplies GitVersion's FullSemVer. Keep source archives and
    // development builds usable without installing a .NET toolchain.
    let version = std::env::var("TINYARCADE_VERSION")
        .ok()
        .filter(|s| !s.is_empty())
        .or_else(|| output("gitversion", &["/nofetch", "/showvariable", "FullSemVer"]))
        .or_else(|| {
            output("git", &["rev-parse", "--short", "HEAD"]).map(|sha| format!("local {sha}"))
        })
        .unwrap_or_else(|| format!("{} local", env!("CARGO_PKG_VERSION")));
    println!("cargo:rustc-env=TINYARCADE_BUILD={version}");
}
