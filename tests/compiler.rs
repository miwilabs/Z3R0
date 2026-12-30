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
    for tool in [env!("CARGO_BIN_EXE_z0boot"), compiler.as_str()] {
        for (i,(source,want)) in [
            (include_str!("../examples/first.z0"),"Hello world\nGo!\nGo!\nGo!\n"),
            ("// words\r\nprint \"Grüezi 🌍\"\r\nprint \"\"","Grüezi 🌍\n\n"),
            (r#"print "a\"b\\c""#,"a\"b\\c\n"),
            ("repeat 0 times print \"no\" end repeat 2 times repeat 2 times print \"x\" end end","x\nx\nx\nx\n"),
            ("repeat 2 times repeat 1 times print \"x\" end end repeat 1 times repeat 1 times print \"y\" end end","x\nx\ny\n"),
            ("fn print() -> i64 { return 8; } fn main() -> i64 { return print(); }","8\n"),
            ("print \"Hello world\"","Hello world\n")
        ].iter().enumerate(){
            let input=format!("{dir}/easy.z0");
            let output=format!("{dir}/easy-{i}-{}.exe",if tool==compiler {"self"}else{"boot"});
            fs::write(&input,source).unwrap();
            let build=Command::new(tool).args([&input,&output]).output().unwrap();
            assert!(build.status.success(),"{source}: {build:?}");
            if i==0 {assert!(fs::read(&output).unwrap()==reference);}
            let result=Command::new(output).output().unwrap();
            assert!(result.status.success());
            assert_eq!(result.stdout,want.as_bytes(),"{source}");
        }
        for bad in ["print","print 3","print \"Hi","repeat 2 print \"x\" end","repeat 3 times","repeat -1 times end","repeat 10001 times end","print \"x\" end","print \"x\" win_exit(1);","repeat 1 times repeat 1 times repeat 1 times repeat 1 times repeat 1 times repeat 1 times repeat 1 times repeat 1 times repeat 1 times end end end end end end end end end"]{
            let input=format!("{dir}/bad.z0");
            let output=format!("{dir}/invalid.exe");
            fs::write(&input,bad).unwrap();
            let result=Command::new(tool).args([&input,&output]).output().unwrap();
            assert!(!result.status.success()&&!std::path::Path::new(&output).exists(),"{bad}");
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
