# knovum-inference-runtime

Prebuilt, relocated, and signed cross-platform C++ inference runtime bundles (`whisper.cpp`, `sherpa-onnx`, `audiocpp`, and `onnxruntime`) for [Knovum](https://github.com/madebyzan/knovum).

## Supported Targets

| Platform | Cargo Target Triple | Release Asset |
| :--- | :--- | :--- |
| macOS Apple Silicon | `aarch64-apple-darwin` | `knovum-inference-runtime-<tag>-macos-arm64.tar.gz` |
| macOS Intel | `x86_64-apple-darwin` | `knovum-inference-runtime-<tag>-macos-x64.tar.gz` |
| Windows x64 | `x86_64-pc-windows-msvc` | `knovum-inference-runtime-<tag>-windows-x64.zip` |

Every release also publishes a `SHA256SUMS.txt` file for integrity verification.

## Local Build

```bash
cargo run --release -- --target aarch64-apple-darwin --out dist/macos-arm64
```

## Cutting a Release

Push a version tag (for example `v1.0.0`) after adding `.github/workflows/release.yml` to build, verify, archive, checksum, and publish all three platforms automatically.
