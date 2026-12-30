# Z3R0 in ten minutes

## Short scripts

Start a file with `print` or `repeat`. You can put a comment after `//`.

```text
repeat 2 times
    print "Knock!"
end
print "Who is there?"
```

This prints “Knock!” twice and then “Who is there?”.

* `print` takes double-quoted text and adds a newline. The compiler counts the UTF-8 bytes.
* Close each `repeat` with `end`. Use whole numbers from 0 to 10000 and nest at most eight levels. Keep counts small since nested loops multiply.
* Spaces or newlines separate the words. Indentation is optional. Leave out semicolons.
* Scripts are complete programs. For variables, arithmetic and functions use the regular syntax below. Existing functions named `print` or `repeat` still work.
* Both Windows executable compilers translate scripts to calls and loops before code generation. There is no interpreter in the executable. The separate standalone kernel edition, DLL and PTX modes are unchanged.

## Functions and numbers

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

## Five more programs

Each example is a complete program. Try changing one input, predicting
the result and recompiling to a new file.

| Example | Main idea | Expected output |
| --- | --- | --- |
| [Iterative Fibonacci](../examples/fibonacci_iter.z0) | Track two numbers in a loop | 55 |
| [Greatest common divisor](../examples/gcd_subtraction.z0) | Repeated subtraction on positive inputs | 15 |
| [Nested branches](../examples/nested_classify.z0) | Choose one of four scores | 49 |
| [Integer square roots](../examples/integer_sqrt.z0) | Stop just before the square exceeds the input | 25 |
| [Count primes](../examples/count_primes.z0) | Use a helper to test small divisors | 10 |

## Diagnose a broken program

Run the following from the repository root. The check compiles in memory
without creating an executable.

```powershell
.\target\debug\z0boot.exe --check examples/count_primes.z0
```

If the bootstrap reports a location such as `sample.z0:3:7`, start at line
3, column 7 and check the preceding line for a missing semicolon. For an
entry point error, define exactly one `fn main() -> i64` with no parameters.
Use `--version` to identify the bootstrap in a bug report.

A successful check means the bootstrap could generate code. It cannot
guarantee that a program terminates or uses memory correctly.
