mod cmake_install;
mod layout;
#[cfg(target_os = "linux")]
mod linux;
mod relocation;

use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::Command;

fn parse_args() -> (String, PathBuf) {
    let mut target = None;
    let mut out = None;
    let mut args = env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--target" => target = args.next(),
            "--out" => out = args.next().map(PathBuf::from),
            other => panic!("Unknown argument: {other}"),
        }
    }
    let target = target.expect("Usage: knovum-inference-builder --target <triple> --out <dir>");
    let out = out.expect("Usage: knovum-inference-builder --target <triple> --out <dir>");
    (target, out)
}

fn main() {
    let (target, out) = parse_args();
    let platform = match target.as_str() {
        "aarch64-apple-darwin" => "macos-arm64",
        "x86_64-apple-darwin" => "macos-x64",
        "x86_64-pc-windows-msvc" => "windows-x64",
        "x86_64-unknown-linux-gnu" => "linux-x64",
        _ => panic!("Unsupported inference target: {target}"),
    };
    let root = if out.is_absolute() {
        out
    } else {
        env::current_dir().unwrap().join(out)
    };
    if let Some(parent) = root.parent() {
        fs::create_dir_all(parent).expect("Output parent directory must be creatable");
    }
    let manifest_path = root.join("inference-runtime-manifest.json");
    cmake_install::install(&target, platform, &root);
    relocation::materialize(&root, &root)
        .expect("Compiled install aliases must remain inside their owner");
    if manifest_path.exists() {
        fs::remove_file(&manifest_path).unwrap();
    }
    let files =
        layout::inventory(&root).expect("Compiled install must contain bounded regular files");
    layout::require_libraries(&files, &target)
        .expect("Compiled supplier inventory must be complete");
    #[cfg(target_os = "linux")]
    if target.contains("linux") {
        linux::verify(&root, &files).expect("Compiled Linux ELF dependencies must be resolvable");
    }
    if target.contains("apple") {
        relocation::relocate(&root, &files)
            .expect("Compiled libraries must resolve only packaged/system dependencies");
        for file in files
            .iter()
            .filter(|p| p.ends_with(".dylib") || p.ends_with(".so"))
        {
            assert!(
                Command::new("codesign")
                    .args(["--force", "--sign", "-"])
                    .arg(root.join(file))
                    .status()
                    .unwrap()
                    .success(),
                "Compiled ad-hoc signing failed"
            );
        }
    }
    assert!(
        Command::new("cmake")
            .arg(format!("-DROOT={}", root.display()))
            .arg(format!("-DTARGET_PLATFORM={platform}"))
            .args(["-P", "cmake/manifest.cmake"])
            .status()
            .unwrap()
            .success(),
        "Inference runtime manifest generation failed"
    );
    println!(
        "Built verified inference runtime for {platform} ({} files) at {}",
        files.len(),
        root.display()
    );
}
