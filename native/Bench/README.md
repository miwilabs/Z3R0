# Z3R0 versus optimized Rust on Windows x64

On this AMD Ryzen 7 1700X the optional Span compiler built a three-function DLL **8.32x faster** than a release Rust build. It found a byte reduction automatically and ran that one loop **6.74x faster** than ordinary optimized Rust. Explicit SSE2 in Rust closed that gap. The other two loops still favor Rust by more than 6x.

## What ran

| Median | Z3R0 Span | Rust 1.100.1 | Faster |
| --- | ---: | ---: | --- |
| Build and link the DLL | 29.13 ms | 242.26 ms | Z3R0 8.32x |
| Unsigned byte sum | 0.02133 ns/B | 0.14376 ns/B | Z3R0 6.74x |
| One-pole integer filter | 11.153 ns/B | 1.786 ns/B | Rust 6.24x |
| Compact and uppercase | 14.661 ns/B | 1.820 ns/B | Rust 8.06x |
| Byte sum with explicit Rust SSE2, separate run | 0.02130 ns/B | 0.02081 ns/B | Rust 1.02x |

Span emitted 3,072 bytes for all three functions. Rust emitted 2,048 bytes with ordinary loops and 3,072 bytes with SSE2 intrinsics. The scalar Z3R0 build produced a 2,560-byte DLL in 65.79 ms and summed bytes at 5.098 ns/B. Span uses fresh process memory in place of a redundant workspace clear and emits SIMD for a narrow loop pattern. Both changes are reflected in the build measurement.

The timing unit is elapsed time divided by input bytes. A single call processes 128 KiB. The fractional nanoseconds measure aggregate throughput over hot buffers. Neither end-to-end request latency nor a single byte operation was timed in isolation.

## Repeat

Run from this folder in PowerShell 7 on Windows x64. The comparison needs a Rust MSVC toolchain and the Microsoft linker. The compiler itself does not require Rust. Use a trusted checkout, as the harness loads and executes newly built DLLs.

    ../Public/build-span.ps1
    ./run.ps1
    ./run.ps1 -Compiler ../Public/out/span.exe
    ./control.ps1 -Compiler ../Public/out/span.exe

If the compiler lives elsewhere, run its build-span.ps1 there and pass the corresponding absolute path with -Compiler to each script. The default run.ps1 uses the scalar z0c.exe. Each invocation writes new results under out/. The SIMD control replaces only the Rust reduction in a separate out/control/ working copy. Its results are in out/control/out/. The sample data in evidence/ remains untouched.

## Measurement protocol

- Both DLLs export three functions with the Windows x64 C ABI. They consume identical byte arrays, operate on separate source and destination buffers and return a 64-bit sum or output length. No filesystem work enters the kernel timer.
- Rust uses no_std, native CPU code generation and opt-level=3. The DLL has no entry routine or default libraries. The benchmark driver is a separate Rust executable. The Z3R0 compiler reads the entire 673-byte test source in one pipe write. Rust reads the corresponding .rs file directly. Rustup resolution, harness compilation and building Z3R0 itself happen outside the timed interval.
- Build times include process launch, source I/O, compilation, linking and writing the DLL. One warmup precedes ten builds per language in alternating order. Existing DLLs are removed before the timer starts. The two compilers perform different levels of optimization and language checking.
- The driver performs 73,878 checks per run across both DLLs. It compares return values, output bytes, untouched output space, two 64-byte guards and unchanged inputs against a reference. It covers seeds 42, 137 and 256, lengths 0 through 255 at offsets 0 through 15, fixed cases, every byte value and sums exceeding 32 bits. Cases overlap and these tests give no universal safety guarantee.
- Each kernel and language gets four warm-up calls per seed. Eight alternating-order samples per seed each include 64 calls on the same buffer. The table divides the two medians of 24 samples. Builds and timings were collected on a shared workstation without CPU isolation. A small difference such as 2% may reflect noise.
- Evidence folders baseline, span and control contain the source and compiler hashes in report.json, elapsed milliseconds in build.csv, and raw nanoseconds in timing.csv. The control hash for kernels.rs refers to the composed Rust source.
- These microbenchmarks establish neither a general language ranking nor a Rattle comparison. Broader work should test full projects, diagnostics, checked memory access and additional hardware before making broader claims.
