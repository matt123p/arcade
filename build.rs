use std::process::Command;

fn output(program: &str, args: &[&str]) -> Option<String> {
    let result = Command::new(program).args(args).output().ok()?;
    let value = String::from_utf8(result.stdout).ok()?.trim().to_owned();
    (result.status.success() && !value.is_empty()).then_some(value)
}

fn prepare_windows_build() {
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
    println!("cargo:rerun-if-changed=assets/TinyArcade.ico");
    println!("cargo:rerun-if-changed=packaging/icon.rc");
    println!("cargo:rerun-if-changed=packaging/build-icon.ps1");
    let status = Command::new("powershell.exe")
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-Command",
            include_str!("packaging/build-icon.ps1"),
        ])
        .status()
        .expect("Failed to start Windows PowerShell for the app icon");
    assert!(status.success(), "Failed to compile the Windows app icon");
    println!("cargo:rustc-link-arg={}", out.join("icon.res").display());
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
    prepare_windows_build();
    println!("cargo:rerun-if-env-changed=TINYARCADE_PRODUCTION");
    println!("cargo:rerun-if-changed=Cargo.toml");
    println!("cargo:rerun-if-changed=build.rs");
    if std::env::var("TINYARCADE_PRODUCTION").as_deref() == Ok("1") {
        println!(
            "cargo:rustc-env=TINYARCADE_BUILD=v{}",
            env!("CARGO_PKG_VERSION")
        );
        return;
    }
    println!("cargo:rerun-if-env-changed=TINYARCADE_VERSION");
    println!("cargo:rerun-if-env-changed=PATH");
    if std::path::Path::new(".git").exists() {
        for path in [".git/HEAD", ".git/refs", ".git/packed-refs"] {
            if std::path::Path::new(path).exists() {
                println!("cargo:rerun-if-changed={path}");
            }
        }
    }
    // Main builds supply GitVersion's FullSemVer. Keep source archives and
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
