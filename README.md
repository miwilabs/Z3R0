# Z3R0

A small systems language that compiles directly to Windows x64 executables.
The compiler is written in Z3R0. A Rust bootstrap builds the first copy from
source using only the standard library.

**Original source preview · MIT**. Compile only trusted programs. The
self-hosted compiler uses fixed-size buffers and has limited error handling.

## Standalone native edition

[Build the Apache-2.0 native compiler](native/Public/README.md) from its pinned Windows x64 bootstrap without an external compiler or linker. This separate subset supports pointer-based programs, nested loops and an optional SSE2 pass. The two dialects have different entry points and are experimental. Use trusted inputs only.

[Compare the native edition with optimized Rust](native/Bench/README.md) using three kernels, the raw results and a hand-written SIMD control. The measurements apply to these workloads only.

## Build your first program with the original preview

Use Windows x64, PowerShell and a current stable Rust toolchain with a working
linker. From a fresh checkout run

```powershell
cargo build --offline --locked
.\target\debug\z0boot.exe --help
.\target\debug\z0boot.exe --check examples/hello.z0
.\target\debug\z0boot.exe examples/hello.z0 target/hello.exe
.\target\hello.exe
```

The program prints `Hello, Z3R0!`. The bootstrap refuses to replace existing
files. Pick a fresh output name when repeating the commands.

## Compile the compiler

```powershell
.\target\debug\z0boot.exe compiler/z0c.z0 target/z0c.exe
.\target\z0c.exe examples/fibonacci.z0 target/fib.exe
.\target\fib.exe
```

The compiler prints `Z0C_OK` on success. The example prints `55`.

[Learn the language](docs/guide.md) · [Reproduce the build](docs/bootstrap.md) ·
[Limitations and reporting](SECURITY.md) · [Contributing](CONTRIBUTING.md)

This repository covers the language and compiler. The supported preview
target is Windows x64. Other emitters in the sources are experimental.
