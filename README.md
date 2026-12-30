# Z3R0

A small systems language that compiles directly to Windows x64 executables.
The compiler is written in Z3R0. A Rust bootstrap builds the first copy from
source using only the standard library.

**Original source preview · MIT**. Compile only trusted programs. The
self-hosted compiler uses fixed-size buffers and has limited error handling.

## Start with an idea

Open [Tell Z3R0](https://z3r0.miwilabs.ch/#talk) and type “Count down from
five to one and say Go!” Press **Write code**. Now try “Start at three
instead.” Watch the first line change, then edit it yourself. The optional
[writer](docs/talk.md) creates ordinary Z3R0 scripts on your device.

## Your first program

Save one line as `first.z0`.

```text
print "Hello world"
```

[Try decimals in the playground](https://z3r0.miwilabs.ch/#play).
One scoop costs CHF 1.25. What do three scoops cost?

```text
scoops = 3
print scoops * 1.25
```

This prints `3.75`. Change 3 to 5 and run it again. You should see `6.25`.
Decimals work in variables, comparisons, loops and functions. For a
fractional answer, write `7.0 / 2` to get `3.5`. The whole-number
expression `7 / 2` still gives `3`.

Now give a player five points for each star. What happens if you change 3 to 6?

```text
stars = 3
print stars * 5
```

Use a function to keep score across rounds. This program prints 15 and
then `You win!`. Change the number of rounds to find the other ending.

```text
function addStar(score)
    return score + 5
end

points = 0
repeat 3 times
    points = addStar(points)
end
print points
if points >= 15 then
    print "You win!"
else
    print "Try again!"
end
```

On Windows x64 with stable Rust and a working linker, run the
[scoring game](examples/score.z0) from a fresh checkout in PowerShell.

```powershell
cargo build --locked --offline
.\target\debug\z0boot.exe examples/score.z0 target/score.exe
.\target\score.exe
```

The game prints `Mia`, `34` and `Level up!`. After editing, use a new output name.
Both compilers lower short scripts to the regular Windows x64 code generator.
You can keep using existing typed programs as written.
[How scripts work](docs/guide.md#short-scripts) · [Try it online](https://z3r0.miwilabs.ch/#play)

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
