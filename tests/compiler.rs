#[test]
fn invalid_programs_are_rejected() {
    for source in [
        "fn main( {",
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
    let dir = format!("target/repro-{}", std::process::id());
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
    for (id, tool) in [env!("CARGO_BIN_EXE_z0boot"), compiler.as_str()]
        .iter()
        .enumerate()
    {
        for (name, expected) in [
            ("hello", 0),
            ("fibonacci", 55),
            ("arithmetic_precedence", 11),
            ("function_calls", 23),
            ("while_loop", 15),
            ("if_else", 29),
        ] {
            let output = format!("{dir}/{name}{id}.exe");
            if std::path::Path::new(&output).exists() {
                fs::remove_file(&output).unwrap();
            }
            assert!(Command::new(tool)
                .arg(format!("examples/{name}.z0"))
                .arg(&output)
                .status()
                .unwrap()
                .success());
            let run = Command::new(&output).output().unwrap();
            assert_eq!(run.status.code(), Some(0), "{tool} {name}");
            if name != "hello" {
                assert_eq!(run.stdout, format!("{expected}\n").as_bytes());
            } else {
                assert_eq!(run.stdout, b"Hello, Z3R0!\n");
            }
        }
    }
}
