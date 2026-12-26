# Z3R0 native compiler subset for Windows x64

This standalone edition builds a compiler, a linker and small native PE programs from Z3R0 source. The compiler itself is written in the same subset. The supplied scripts use Windows PowerShell or PowerShell 7, cmd.exe and the Windows loader. The native build needs no external SDK, package manager or separate linker.

## First run

Inspect the bootstrap and its provenance before executing it. Use a working directory you control and trusted sources. From this directory in PowerShell, run the following commands.

~~~powershell
.\verify.ps1
.\compile.ps1 examples/sanitize.z0 out/filter.exe
cmd.exe /d /c 'out\filter.exe <examples\sanitize.z0 >out\sample.txt'
Get-Content out/sample.txt
.\compile.ps1 examples/sum.z0 out/checksum.exe -Span
cmd.exe /d /c 'out\checksum.exe <out\bytes.bin >out\checksum.bin'
[BitConverter]::ToUInt32([IO.File]::ReadAllBytes("$PWD/out/checksum.bin"),0)
~~~

The filter converts lowercase ASCII to uppercase and removes most control bytes. The checksum adds the bytes from 0 through 255 and should print 32640. Choose new output filenames on subsequent runs. The wrapper refuses to overwrite existing files. It locates the parser cursor near errors, which can be a few bytes past the actual mistake.

## What changed

* The scalar compiler recognizes loop-scoped `continue` and restores the enclosing loop target after nested loops.
* Common signed 64-bit local accesses use direct frame-relative moves. Simple integer literal operands emit immediate arithmetic, shifts or comparisons. The full expression parser handles casts, tighter operators and large literals.
* The optional `-Span` build recognizes a typed byte addition loop, independent of names. It emits SSE2 operations for 64-byte groups. The base loop handles all remaining bytes. It also uses the Windows process loader's fresh zero-filled workspace, which limits this faster compiler to one invocation per process.
* `build.ps1` produces `out/z0c.exe`. `build-span.ps1` composes the byte pass with the scalar source and produces `out/span.exe`. Each build confirms that two consecutive self-builds give identical hashes. The latter script checks exact insertion points before generating `out/span-compiler.z0`.

## Byte reduction contract

~~~text
while cursor<limit {
    amount+=input[cursor] as i64
    cursor+=1
}
~~~

The three distinct scalar locals are i64. The source is a *u8 parameter. It must point to readable bytes disjoint from the loop's local variables, with no concurrent mutations. Signed limits below 64 and nonzero cursor starts follow the scalar path. For a zero start and length n of at least 64, the prefix consumes 64 times floor(n/64) bytes. Two pairs of 64-bit accumulators add the unsigned sums of groups of eight bytes. The code folds them into the existing amount and updates cursor before entering the unmodified tail loop. Unaligned loads stay inside the specified span. This pass only covers the exact loop shape above. It does not vectorize general computations.

## Reproduction and limits

`verify.ps1` rebuilds the tagged compiler and both candidates. It checks the expected hashes, runs direct byte comparisons for three seeds, checks nested loops and invalid inputs, and checks the command wrapper. The boundary suite covers offsets 0 through 15, lengths -1 through 261 and starts 0 and 1. It runs three random inputs and one all-255 input. It also sums the full 124,999 bytes of each input. The tests compare independent expected values with all three compilers wherever the source is supported. The count of output bytes is a compiler regression metric, not a language benchmark.

The scalar and optimized binaries depend on the Windows x64 ABI. The subset has raw pointers, direct native instruction support, fixed compiler buffers and hash-based identifier matching. It has no general memory safety guarantee. Compile and execute trusted code only. Use a regular input file because the starter performs one read. Keep compiler input below 125,000 bytes, with fewer than 59,000 tokens, and use ASCII source. The `forge` entry in the examples takes workspace, source, length and destination, and returns the number of output bytes. Negative values encode errors. Other exports without a process entry produce a DLL. Confirm that the filename suffix matches the intended target.

## Provenance and distribution

`bootstrap/linklean.z0`, `bootstrap/linklean.exe` and `bootstrap/LICENSE-Apache-2.0` are unchanged copies of the original [MIWI Pack v0.2.0-preview build tools and license](https://github.com/miwilabs/miwi-pack/tree/4482ab3cbf44d90f84559bdb7c6beab03031d14c). The license file was renamed from LICENSE. The source of the scalar derivative is compiler.z0. Its header marks the modifications. The native bootstrap is a trust assumption. Byte-identical self-builds demonstrate reproducibility, not independent verification of that initial executable.

The native compiler, scripts, examples and sibling benchmark suite are licensed under [Apache-2.0](../LICENSE). The earlier preview at the repository root keeps its original MIT license.
