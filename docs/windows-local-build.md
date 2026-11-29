# Rebuild in the Windows workspace

The deliverable was built with Rust 1.100.1 and the Visual Studio 2022
x64 MSVC toolchain. The workspace keeps a local Rust toolchain and Cargo
cache because the host rustup shim could not finish setup under the
managed workspace permissions. These local directories are Git-ignored.

Open an x64 Developer PowerShell for Visual Studio and change to
the repository root. For this workspace, select the installed compiler
and dependency cache.

```powershell
$env:CARGO_HOME = Join-Path (Get-Location).Path '.cargo-local'
$localRust = Join-Path (Get-Location).Path '.rustup-local/toolchains/stable-x86_64-pc-windows-msvc/bin'
$env:Path = "$localRust;$env:Path"
rustc --version
cargo fmt --all -- --check
cargo check --workspace --all-targets --offline --locked
cargo clippy -p veloxpdf -p veloxpdf-cli -p veloxpdf-ffi --all-targets --offline --locked --no-deps -- -D warnings
cargo test --workspace --offline --locked
cargo build --workspace --release --offline --locked
cargo bench -p veloxpdf --bench render --offline --locked
python examples/render.py
```

On a fresh checkout with Rust installed through rustup, run the same
Cargo commands from a developer shell without the two local path
settings or the offline flag.

The Java tests use JDK 25 and the absolute path to the compiled DLL.

```powershell
$dll = (Resolve-Path target/release/veloxpdf_native.dll).Path
mvn -f bindings/java/pom.xml -Pnative-tests "-Dveloxpdf.library=$dll" verify
```
