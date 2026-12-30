#[path = "../playground/preview.rs"]
mod playground;

#[test]
fn invalid_programs_are_rejected() {
    for source in [
        "fn main( {",
        "fn helper() -> i64 { return 0; }",
        "fn main(x: i64) -> i64 { return x; }",
        "fn main() -> bool { return true; }",
        "fn main() -> i64 { return 0; } fn main() -> i64 { return 1; }",
        "fn main() -> i64 { return missing(); }",
        "fn main() -> i64 { return x; }",
    ] {
        assert!(z3r0::compile_z0_sys_to_pe64(source).is_err(), "{source}");
    }
}

#[test]
fn refuses_overwrite() {
    let output = std::env::temp_dir().join(format!("z0-test-{}.exe", std::process::id()));
    let mut f = std::fs::File::create_new(&output).unwrap();
    std::io::Write::write_all(&mut f, b"original").unwrap();
    drop(f);
    let res = std::process::Command::new(env!("CARGO_BIN_EXE_z0boot"))
        .arg("examples/hello.z0")
        .arg(&output)
        .output()
        .unwrap();
    assert!(!res.status.success());
    assert_eq!(std::fs::read(&output).unwrap(), b"original");
    std::fs::remove_file(output).unwrap();
}

#[cfg(all(windows, target_arch = "x86_64"))]
#[test]
fn bootstrap_and_examples() {
    use std::{fs, process::Command};
    let dir = format!(
        "target/repro-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    );
    fs::create_dir_all(&dir).unwrap();
    let mut compiler = env!("CARGO_BIN_EXE_z0boot").to_owned();
    let mut stages = vec![];
    for i in 1..=3 {
        let output = format!("{dir}/stage{i}.exe");
        if std::path::Path::new(&output).exists() {
            fs::remove_file(&output).unwrap();
        }
        assert!(Command::new(&compiler)
            .args(["compiler/z0c.z0", &output])
            .status()
            .unwrap()
            .success());
        stages.push(fs::read(&output).unwrap());
        compiler = output;
    }
    assert!(stages[0] == stages[1] && stages[1] == stages[2]);
    for (case, source, code) in [
        (
            "duplicate",
            "fn main() -> i64 { return 0; } fn main() -> i64 { return 1; }".to_owned(),
            5,
        ),
        (
            "params",
            "fn main(x: i64) -> i64 { return x; }".to_owned(),
            5,
        ),
        (
            "bad_type",
            "fn main() -> bool { return true; }".to_owned(),
            5,
        ),
        (
            "unknown_name",
            "fn main() -> i64 { return y; }".to_owned(),
            5,
        ),
        ("bad_op", "fn main() -> i64 { return 1 + ; }".to_owned(), 5),
        ("bad_char", "fn main() -> i64 { return 2$; }".to_owned(), 5),
        (
            "missing_semicolon",
            "fn main() -> i64 { return 0 }".to_owned(),
            5,
        ),
        (
            "missing_paren",
            "fn main() -> i64 { return (1+2; }".to_owned(),
            5,
        ),
        ("source_limit", " ".repeat(262140), 4),
        ("token_limit", "1 ".repeat(32769), 4),
        (
            "missing_brace",
            "fn main() -> i64 { return 1;".to_owned(),
            5,
        ),
        (
            "undefined_function",
            "fn main() -> i64 { return missing(); }".to_owned(),
            5,
        ),
        ("invalid_top_level", "return 42;".to_owned(), 5),
    ] {
        let input = format!("{dir}/{case}.z0");
        let output = format!("{dir}/{case}.exe");
        fs::write(&input, source).unwrap();
        let run = Command::new(&compiler)
            .args([&input, &output])
            .output()
            .unwrap();
        assert_eq!(run.status.code(), Some(code), "{case}");
        assert!(!std::path::Path::new(&output).exists());
        assert_eq!(
            run.stdout,
            if code == 4 {
                "z0c: compiler limit exceeded\n"
            } else {
                "z0c: invalid source\n"
            }
            .as_bytes()
        );
    }

    // Both front ends must produce precisely the original machine code.
    let classic = r#"fn main() -> i64 {
        win_print_str("Hello world\n",12);
        let mut a:i64=3;
        while a>0 { a=a-1; win_print_str("Go!\n",4); }
        win_exit(0); return 0;
    }"#;
    let reference = z3r0::compile_z0_sys_to_pe64(classic).unwrap();
    // The final numeric print uses the existing startup formatter.
    let hand_written = r#"fn double(n:i64) -> i64 { return n*2; }
        fn main() -> i64 {
            let mut points:i64=3;
            let mut counter:i64=4;
            while counter>0 { counter=counter-1; points=double(points); }
            if points>=40 { points=points+5; } else { points=0; }
            return points;
        }"#;
    let native = z3r0::compile_z0_sys_to_pe64(hand_written).unwrap();
    let scripts = [
        (include_str!("../examples/first.z0"), "Hello world\nGo!\nGo!\nGo!\n"),
        (include_str!("../examples/bonus.z0"), "53\n"),
        (include_str!("../examples/score.z0"), "Mia\n34\nLevel up!\n"),
        ("// words\r\nprint \"Grüezi 🌍\"\r\nprint \"\"","Grüezi 🌍\n\n"),
        (r#"print "a\"b\\c""#,"a\"b\\c\n"),
        ("repeat 0 times print \"no\" end repeat 2 times repeat 2 times print \"x\" end end","x\nx\nx\nx\n"),
        ("repeat 2 times repeat 1 times print \"x\" end end repeat 1 times repeat 1 times print \"y\" end end","x\nx\ny\n"),
        ("fn print() -> i64 { return 8; } fn main() -> i64 { return print(); }","8\n"),
        ("print \"Hello world\"","Hello world\n"),
        ("print 3", "3\n"),
        ("stars = 3\nprint stars * 5", "15\n"),
        ("coins = 8 bonus = 4 print (coins + bonus) / 2", "6\n"),
        ("score = 9 if score >= 10 then print \"You win!\" else print \"Try again!\" end", "Try again!\n"),
        ("lives = 3 repeat 3 times print lives lives = lives - 1 end print \"Game over!\"", "3\n2\n1\nGame over!\n"),
        ("function double(n) return n * 2 end print double(4) print double(9)", "8\n18\n"),
        ("let x=2 x=x+3 print (x+4)*2 print 8-6/2 print -7%3", "18\n5\n-1\n"),
        ("print -9223372036854775807-1 print 0 print 9223372036854775807+1", "-9223372036854775808\n0\n-9223372036854775808\n"),
        ("if false then print 1 else print 2 end if 2 is 2 print 3 end", "2\n3\n"),
        ("n=0 while n<4 do n=n+1 if n%2==0 print n end end", "2\n4\n"),
        ("a=2 b=3 repeat a times repeat b times a=a+1 end end print a", "8\n"),
        ("n=0 if n!=0 and 20/n>0 print 0 else print 1 end print not false or false", "1\n1\n"),
        ("function inc(n) n=n+1 return n end n=4 print inc(inc(n)) print n", "6\n4\n"),
        ("function fact(n) if n<=1 then return 1 end return n*fact(n-1) end print fact(6)", "720\n"),
        ("function say(text word, n) repeat n times print word end end say(\"Hi\",2)", "Hi\nHi\n"),
        ("function seven() return 7 end function add(a,b) return a+b end print add(seven(),3)", "10\n"),
        ("function six(a,b,c,d,e,f) return a+b+c+d+e+f end print six(1,2,3,4,5,6)", "21\n"),
        ("name=\"Mia\" other=name name=\"Grüezi 🌍\" print name print other if name != other print 2 end", "Grüezi 🌍\nMia\n2\n"),
        ("answer=\"yes\" if answer is \"yes\" and true then print \"OK\" else print \"no\" end","OK\n"),
        ("function win_exit(x) return x+2 end print win_exit(3)", "5\n"),
        ("function main(x) return x end print main(5)", "5\n"),
        ("print 3 << 2 print 7 & 2 print true and not false", "12\n2\n1\n"),
        (include_str!("../examples/scoops.z0"), "3.75\n"),
        ("print 7/2 print 7.0/2 print 7/2.0 print 7.0/2.0", "3\n3.5\n3.5\n3.5\n"),
        ("print 0.1+0.2 print 0.1+0.2 is 0.3 print .05+1.2 print 0.000000001", "0.3\n1\n1.25\n0.000000001\n"),
        ("print 1.5+2*3 print (1.5+2)*3 print 1.5+7/2 print 1/2+1.5", "7.5\n10.5\n4.5\n1.5\n"),
        ("print -5.25%2 print 5%.75 print -4.5/-2.5 print 0.00 print -0.00", "-1.25\n0.5\n1.8\n0\n0\n"),
        ("price=1.25 total=0 repeat 3 times total=total+price end print total", "3.75\n"),
        ("n=0 while n < 1.0 do n=n+.25 end if n>=1 and n<1.5 then print n else print 0 end","1\n"),
        ("function half(n) return n/2 end print half(7.0) print half(-3.5)", "3.5\n-1.75\n"),
        ("function bonus(n) return n*1.25 end print bonus(4) print bonus(1.5)", "5\n1.875\n"),
        ("function cost(n) if n>0 then return 1.25+cost(n-1) else return 0 end end print cost(3)", "3.75\n"),
        ("function show(text label,n) print label print n end show(\"Price\",2.50)", "Price\n2.5\n"),
        ("a=1 if true a=2.5 end b=2 print b+a print (b+2)*a print b < a print a!=b", "4.5\n10\n1\n1\n"),
        ("print 2.0/3 print -.000000001/2 print .000000001*.5 print -1.0/3", "0.666666667\n-0.000000001\n0.000000001\n-0.333333333\n"),
        ("print 9223372036.854775807 print -9223372036.854775807 print 4000000000.25*1.5", "9223372036.854775807\n-9223372036.854775807\n6000000000.375\n"),
        ("x=0.0 print x!=0 and 42.0/x>0 print true or (1.0/x) print not 0.0","0\n1\n1\n"),
        ("print \"1.25\" // 3.14\nprint 1_000.25-0.5 print 1.25==1.250", "1.25\n999.75\n1\n"),
    ];
    let invalid = [
        "print", "print 3 +", "print \"Hi", "repeat 2 print \"x\" end", "repeat 3 times",
        "repeat -1 times end", "repeat 10001 times end", "print \"x\" end",
        "print \"x\" win_exit(1);", "win_exit(1)", "print load64(1)",
        "repeat 1 times repeat 1 times repeat 1 times repeat 1 times repeat 1 times repeat 1 times repeat 1 times repeat 1 times repeat 1 times end end end end end end end end end",
        "print unknown", "x = x+1", "if 1 print 2", "else print 2 end", "print 1/0",
        "let struct=1 print struct", "function sizeof(x) return x end print sizeof(1)",
        "if true inside=2 end print inside", "while 0 print 1", "let x=2 x=\"abc\"",
        "function f(n) return n end print f()", "function f(x,x) return 1 end",
        "function f() return 1 end function f() return 2 end", "return 1",
        "function f(n) return n end print f(\"invalid\")", "function f(text n) print n end f(12)",
        "function f() return x end x=5 print f()", "print \"Hi\" + 1",
        "print 1.2.3", "print 1.", "print .", "print 0.0000000001",
        "print 9223372036.854775808", "print 9223372037.0", "print 1.0/0.0",
        "repeat 2.5 times print 1 end", "x=.25 repeat x times end",
        "print 1.5 & 1", "print 1 << 2.5", "print 4.5 % .0", "print 1.1_2",
    ];
    for (source, want) in scripts {
        if !source.starts_with("fn ") {
            assert_eq!(playground::preview(source).unwrap(), want, "{source}");
        }
    }
    for source in invalid {
        assert!(playground::preview(source).is_err(), "{source}");
    }
    for (id, tool) in [env!("CARGO_BIN_EXE_z0boot"), compiler.as_str()]
        .iter()
        .enumerate()
    {
        let input = format!("{dir}/easy.z0");
        for (i, (source, want)) in scripts.iter().enumerate() {
            let output = format!("{dir}/easy-{i}-{id}.exe");
            fs::write(&input, source).unwrap();
            let build = Command::new(tool).args([&input, &output]).output().unwrap();
            assert!(build.status.success(), "{source}: {build:?}");
            let bytes = fs::read(&output).unwrap();
            if i == 0 {
                assert!(bytes == reference);
            }
            if i == 1 {
                assert!(bytes == native);
            }
            if id == 1 {
                assert!(
                    bytes == fs::read(format!("{dir}/easy-{i}-0.exe")).unwrap(),
                    "different output for {source}"
                );
            }
            let result = Command::new(&output)
                .output()
                .unwrap_or_else(|e| panic!("Cannot run {output} for {source}: {e}"));
            assert!(result.status.success(), "{source}: {result:?}");
            assert_eq!(result.stdout, want.as_bytes(), "{source}");
        }
        // Invalid decimal arithmetic must reach the error path before x64 DIV.
        for (n, src) in [
            "n=0.0 print 1/n",
            "n=0 print 1.0%n",
            "print 9223372036.854775807+.000000001",
            "print -9223372036.854775807-.000000001",
            "print 9223372036.854775807*2.0",
            "print 9223372036.854775807/0.000000001",
        ]
        .iter()
        .enumerate()
        {
            assert!(playground::preview(src).is_err(), "{src}");
            let output = format!("{dir}/decimal-error-{n}-{id}.exe");
            fs::write(&input, src).unwrap();
            let build = Command::new(tool).args([&input, &output]).output().unwrap();
            assert!(build.status.success(), "{src}: {build:?}");
            let run = Command::new(&output).output().unwrap();
            assert_eq!(run.status.code(), Some(1), "{src}");
            assert_eq!(run.stdout, b"Decimal out of range or division by zero.\n");
        }
        for bad in invalid {
            let output = format!("{dir}/invalid.exe");
            fs::write(&input, bad).unwrap();
            let result = Command::new(tool).args([&input, &output]).output().unwrap();
            assert!(
                !result.status.success() && !std::path::Path::new(&output).exists(),
                "{bad}"
            );
        }
    }

    for (id, tool) in [env!("CARGO_BIN_EXE_z0boot"), compiler.as_str()]
        .iter()
        .enumerate()
    {
        for (name, expected) in [
            ("examples/hello", 0),
            ("examples/fibonacci", 55),
            ("examples/arithmetic_precedence", 11),
            ("examples/function_calls", 23),
            ("examples/while_loop", 15),
            ("examples/if_else", 29),
            ("examples/gcd_subtraction", 15),
            ("examples/fibonacci_iter", 55),
            ("examples/nested_classify", 49),
            ("examples/integer_sqrt", 25),
            ("examples/count_primes", 10),
            ("tests/cases/signed_add_sub_mul", 2),
            ("tests/cases/signed_div_rem", 443),
            ("tests/cases/shifts_arith_and_left", 8),
            ("tests/cases/bitwise_ops_signed", 213),
            ("tests/cases/signed_comparisons_if", 255),
            ("tests/cases/loop_rem_and_branch", 28),
            ("tests/cases/shift_bitwise_loop_neg", -22),
            ("tests/cases/arg_order_4", 3575),
            ("tests/cases/mutual_calls", 63),
            ("tests/cases/tree_recursion", 288),
            ("tests/cases/repeated_calls", 67),
            ("tests/cases/nested_loops", 100),
        ] {
            let output = format!("{dir}/{}{id}.exe", name.rsplit('/').next().unwrap());
            if std::path::Path::new(&output).exists() {
                fs::remove_file(&output).unwrap();
            }
            assert!(Command::new(tool)
                .arg(format!("{name}.z0"))
                .arg(&output)
                .status()
                .unwrap()
                .success());
            let run = Command::new(&output).output().unwrap();
            assert_eq!(run.status.code(), Some(0), "{tool} {name}");
            if name != "examples/hello" {
                assert_eq!(run.stdout, format!("{expected}\n").as_bytes());
            } else {
                assert_eq!(run.stdout, b"Hello, Z3R0!\n");
            }
        }
    }
}
