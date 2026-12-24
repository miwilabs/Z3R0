# Bootstrap and verification

Run `cargo test --offline --locked -j 1` on Windows x64.
The integration test builds three stages from the same `compiler/z0c.z0`.

| Stage | Built by | Output |
| --- | --- | --- |
| 1 | Rust bootstrap in src | Native Z3R0 compiler |
| 2 | Stage 1 | Rebuilt compiler |
| 3 | Stage 2 | Rebuilt compiler |

The test compares all three files byte for byte, then builds and runs the
examples and conformance cases through both the bootstrap and stage 3. It checks stdout and exit
status. Separate tests exercise malformed programs in the Rust frontend and
output overwrite protection in z0boot.

A match establishes a fixed point for this source and environment. It says
nothing about the correctness of every generated executable. Other hosts skip
the Windows integration test.

## Before a stable release

- Validate buffer limits, input lengths and error paths in the self-host.
- Reject malformed input consistently in both frontends.
- Expand differential tests for integer boundaries, memory and diagnostics.
- Repeat on a clean second Windows installation and review the release contents.
- Test additional code generators separately before advertising support.

## Input checks

The self-host rejects source at 262,140 bytes or larger. Its token table has
32,768 entries including the end marker. Capacity errors exit with code 4.
Selected syntax errors exit with code 5. Tests cover both limits, invalid entry signatures, duplicate functions,
unknown names, broken expressions, missing delimiters and stray input. These checks do
not establish memory safety. Use trusted input only.
