# knovum-inference-runtime

Prebuilt, relocated, and signed cross-platform C++ inference runtime bundles (`whisper.cpp`, `sherpa-onnx`, `audiocpp`, and `onnxruntime`) for [Knovum](https://github.com/madebyzan/knovum).

[![Latest release](https://img.shields.io/github/v/release/madebyzan/knovum-inference-runtime?label=release&color=2563eb)](https://github.com/madebyzan/knovum-inference-runtime/releases/latest)
[![Build and publish](https://img.shields.io/github/actions/workflow/status/madebyzan/knovum-inference-runtime/release.yml?label=release%20workflow)](https://github.com/madebyzan/knovum-inference-runtime/actions/workflows/release.yml)
[![License: MIT](https://img.shields.io/badge/license-MIT-16a34a)](LICENSE)

## Supported Targets

| Platform | Cargo Target Triple | Release Asset |
| :--- | :--- | :--- |
| macOS Apple Silicon (14+) | `aarch64-apple-darwin` | `knovum-inference-runtime-<tag>-macos-arm64.tar.gz` |
| macOS Intel (14+) | `x86_64-apple-darwin` | `knovum-inference-runtime-<tag>-macos-x64.tar.gz` |
| Windows x64 | `x86_64-pc-windows-msvc` | `knovum-inference-runtime-<tag>-windows-x64.zip` |
| Linux x64 (glibc) | `x86_64-unknown-linux-gnu` | `knovum-inference-runtime-<tag>-linux-x64.tar.gz` |

Every release also publishes a `SHA256SUMS.txt` file for integrity verification.

## Consuming in Knovum

[Knovum](https://github.com/madebyzan/knovum) fetches these prebuilt archives automatically during desktop builds and verifies every download against pinned SHA-256 digests in `src-tauri/crates/inference-libraries/build_support/prebuilt.rs`.

## Local Build

Requires Rust and CMake `4.3.4` (matching CI):

```bash
# macOS Apple Silicon (set MACOSX_DEPLOYMENT_TARGET=14.0 on macOS)
MACOSX_DEPLOYMENT_TARGET=14.0 cargo run --release -- --target aarch64-apple-darwin --out dist/macos-arm64

# macOS Intel
MACOSX_DEPLOYMENT_TARGET=14.0 cargo run --release -- --target x86_64-apple-darwin --out dist/macos-x64

# Windows x64
cargo run --release -- --target x86_64-pc-windows-msvc --out dist/windows-x64

# Linux x64
cargo run --release -- --target x86_64-unknown-linux-gnu --out dist/linux-x64
```

## Cutting a Release

Push a `v*` tag (for example `v0.0.3`) to trigger [`.github/workflows/release.yml`](.github/workflows/release.yml), which builds, relocates, signs, verifies, packages, checksums (`SHA256SUMS.txt`), and publishes all four platforms to GitHub Releases automatically. You can also run the workflow manually via `workflow_dispatch` to validate builds without publishing a release.

After publishing a new release, update the pinned tag and SHA-256 checksums in `madebyzan/knovum` (`src-tauri/crates/inference-libraries/build_support/prebuilt.rs`).
