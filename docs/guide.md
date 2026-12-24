# Z3R0 in ten minutes

Start with [the build instructions](../README.md). Save this as `sum.z0`.

```rust
fn main() -> i64 {
    let mut i: i64 = 1;
    let mut acc: i64 = 0;
    while i < 6 {
        acc = acc + i;
        i = i + 1;
    }
    return acc;
}
```

Compile and run it from the repository root.

```powershell
.\target\debug\z0boot.exe sum.z0 target/sum.exe
.\target\sum.exe
```

You should see 15. The loop adds 1 through 5. Change 6 to 7 and use a new
output name. The result should be 21.

## Reading a program

* `fn` declares a function. The arrow introduces its return type.
* `i64` stores a signed 64-bit integer. Use `let mut` for reassignment.
* Braces group statements. End assignments and returns with a semicolon.
* The runtime prints the integer returned by `main` followed by a newline.
  The Windows process exits with status zero.
* For direct output use `win_print_str(pointer, byte_count)`. See
  [hello](../examples/hello.z0) for an explicit `win_exit(0)` that skips
  printing the return value. Incorrect lengths can read past the string.

## Exercises

1. Predict [arithmetic precedence](../examples/arithmetic_precedence.z0).
   Multiplication binds first. The result is 11.
2. Trace [both branches](../examples/if_else.z0). The result is 29.
3. Follow [nested calls](../examples/function_calls.z0). The result is 23.
4. Find the stopping condition in [Fibonacci](../examples/fibonacci.z0).
   Keep inputs small. Its work grows quickly.

Use short ASCII paths and small sources for the self-hosted compiler. Use the
Rust bootstrap first for diagnostics. The two parsers have separate implementations.
