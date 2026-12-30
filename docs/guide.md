# Z3R0 in ten minutes

Want help writing a first draft? Try [Tell Z3R0](https://z3r0.miwilabs.ch/#talk)
or [see what you can ask](talk.md).

## Short scripts

[Open the playground](https://z3r0.miwilabs.ch/#play), choose a lesson
and press **Run**. **Save .z0** downloads your code. Each example below is
a complete program. Indentation helps you read it and `//` starts a comment.

### Give a value a name

```text
player = "Mia"
stars = 3
stars = stars + 1
print player
print stars * 5
```

The first `=` creates a variable. The next one changes its value.
Mia now has four stars, so this prints `Mia` and `20` on separate lines.
You can write `let stars = 3` too. Keep text in double quotes and use
a different name when you switch between text and numbers.

### Do the math

```text
print 2 + 3 * 4
print (2 + 3) * 4
print 7 / 2
print 7 % 2
```

You get 14, 20, 3 and 1. Parentheses go first. Use `+` to add,
`-` to subtract and `*` to multiply. Whole-number division keeps the whole part
and `%` gives the remainder. Use a nonzero divisor. If you calculate
the divisor, check it before dividing.

### Try decimals

An ice cream shop charges CHF 1.25 per scoop. Start with
[three scoops](../examples/scoops.z0), then try a different price.

```text
scoops = 3
print scoops * 1.25
```

You get `3.75`. Use a point for the decimal separator. You can write
`0.5` or `.5` for one half. Try these four calculations.

```text
print 0.1 + 0.2
print 7 / 2
print 7.0 / 2
print 2.0 / 3
```

The results are `0.3`, `3`, `3.5` and `0.666666667`. To keep the
fraction in a division, give at least one side a decimal point.

```text
function half(amount)
    return amount / 2
end

total = 0
repeat 3 times
    total = total + 1.25
end
if total < 4.0 then
    print half(total)
end
```

This prints `1.875`. A variable can start at zero and collect decimals.
The compiler gives each variable, function input and return value one
numeric type across the script. If a function receives a decimal for an
input, that input uses decimals for every call. Keep repeat counts and
bit operations in whole numbers.

### Choose an ending

```text
player = "Mia"
score = 9
if player is "Mia" and score >= 10 then
    print "You win!"
else
    print "Try again!"
end
```

Change 9 to 10 to win. `is` and `==` compare two values, and `!=`
checks whether they differ. Use `<`, `<=`, `>` and `>=` for numbers.
Combine tests with `and`, `or` and `not`. A true test gives 1 and a false
one gives 0. Leave out `else` if you only need the first action.

### Repeat an action

```text
repeat 2 times
    print "Knock!"
end
print "Who is there?"
```

This prints “Knock!” twice and then “Who is there?”.

You can also use `repeat stars times` after giving `stars` a value.
The program checks the count once. Use `while` to check a rule each time.

```text
lives = 3
while lives > 0 do
    print lives
    lives = lives - 1
end
```

This counts down from 3 to 1. A new name inside a loop or branch lives
until the block ends. Create it before the block if you need it later.

### Make a function

```text
function double(n)
    return n * 2
end

function cheer(text name, count)
    repeat count times
        print name
    end
end

cheer("Mia", double(2))
```

This prints Mia four times. Put functions at the top of the file,
before you call them. Pass up to six inputs in parentheses. Inputs are
numbers unless you write `text` before a name. A function can print,
call another function or return a number. Without `return` it gives 0.

Put it all together in [the scoring game](../examples/score.z0).
For a second challenge, predict the last number in [bonus.z0](../examples/bonus.z0).

### How the same file runs

* The browser uses the [bootstrap parser and a bounded evaluator](../playground/preview.rs).
  It accepts up to 4,096 UTF-8 bytes, limits steps and nesting and stops at 8,192 output bytes.
* Both Windows x64 compilers turn scripts into ordinary native code. The executable
  has no interpreter or browser limits. Literal repeat counts range from 0 to
  10,000 and you can nest up to eight repeats. Choose a stopping rule for every loop.
* Whole numbers use signed 64-bit integers. Addition, subtraction and multiplication
  wrap on overflow. Division truncates toward zero. A computed zero divisor or
  dividing the smallest integer by -1 stops a native program.
* Short scripts store decimals as signed integers scaled by 1,000,000,000.
  The range is -9223372036.854775807 through 9223372036.854775807.
  Use up to nine digits after the point. Decimal products and quotients
  round to the nearest billionth, with ties rounded away from zero.
  Decimal overflow and division by zero stop the program with an error.
  Printing leaves off trailing fractional zeroes.
* Use one syntax per file. The typed form below works as before. The separate
  standalone kernel edition, DLL and PTX modes keep their existing syntax.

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
