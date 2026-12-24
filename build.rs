use std::process::Command;

fn output(program: &str, args: &[&str]) -> Option<String> {
    let result = Command::new(program).args(args).output().ok()?;
    let value = String::from_utf8(result.stdout).ok()?.trim().to_owned();
    (result.status.success() && !value.is_empty()).then_some(value)
}

fn stage_openxr_loader() {
    if !cfg!(windows) || std::env::var("CARGO_CFG_TARGET_OS").unwrap() != "windows" {
        return;
    }
    let arch = match std::env::var("CARGO_CFG_TARGET_ARCH").unwrap().as_str() {
        "x86_64" => "x64",
        "x86" => "win32",
        "aarch64" => "arm64",
        _ => return,
    };
    // Cargo puts OUT_DIR at <profile>/build/<package-hash>/out.
    let out = std::path::PathBuf::from(std::env::var_os("OUT_DIR").unwrap());
    let dll = out.ancestors().nth(3).unwrap().join("openxr_loader.dll");
    println!("cargo:rerun-if-changed=build-openxr.ps1");
    println!("cargo:rerun-if-changed={}", dll.display());
    let status = Command::new("powershell.exe")
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-Command",
            include_str!("build-openxr.ps1"),
        ])
        .env("OPENXR_ARCH", arch)
        .status()
        .expect("Failed to start Windows PowerShell for the OpenXR loader");
    assert!(
        status.success(),
        "Failed to prepare the Windows OpenXR loader"
    );
    let loader = std::fs::read(out.join("openxr_loader.dll")).unwrap();
    if std::fs::read(&dll).ok().as_ref() != Some(&loader) {
        std::fs::write(&dll, loader)
            .expect("Failed to install openxr_loader.dll beside Tiny Arcade");
    }
}

fn main() {
    stage_openxr_loader();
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
