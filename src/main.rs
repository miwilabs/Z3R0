use std::{env, fs, io::Write, process::ExitCode};
const HELP: &str = "Z3R0 bootstrap compiler for Windows x64
Usage:
  z0boot INPUT.z0 OUTPUT.exe    Compile to a new file
  z0boot --check INPUT.z0       Compile in memory, without writing
  z0boot --version              Print version
  z0boot --help                 Print this guide

Example: z0boot examples/hello.z0 target/hello.exe";
fn run() -> Result<(), String> {
    let args: Vec<_> = env::args_os().skip(1).collect();
    if args.len() == 1 && (args[0] == "--help" || args[0] == "-h") {
        println!("{HELP}");
        return Ok(());
    }
    if args.len() == 1 && args[0] == "--version" {
        println!("z0boot {}", env!("CARGO_PKG_VERSION"));
        return Ok(());
    }
    if args.len() != 2 || (args[0].to_string_lossy().starts_with('-') && args[0] != "--check") {
        return Err(HELP.into());
    }
    let check = args[0] == "--check";
    let path = std::path::Path::new(&args[usize::from(check)]);
    let src = fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let bytes =
        z3r0::compile_z0_sys_to_pe64(&src).map_err(|e| format!("{}:{e}", path.display()))?;
    if check {
        println!("Checked {}", path.display());
        return Ok(());
    }
    let mut output = fs::OpenOptions::new()
        .create_new(true)
        .write(true)
        .open(&args[1])
        .map_err(|e| format!("output: {e}"))?;
    output.write_all(&bytes).map_err(|e| format!("write: {e}"))
}
fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("z0boot: {e}");
            ExitCode::FAILURE
        }
    }
}
