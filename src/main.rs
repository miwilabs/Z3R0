use std::{env, fs, io::Write, process::ExitCode};
fn run() -> Result<(), String> {
    let args: Vec<_> = env::args_os().skip(1).collect();
    if args.len() != 2 {
        return Err("usage: z0boot INPUT.z0 OUTPUT.exe (new file)".into());
    }
    let src = fs::read_to_string(&args[0]).map_err(|e| format!("input: {e}"))?;
    let bytes = z3r0::compile_z0_sys_to_pe64(&src)?;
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
