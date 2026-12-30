//! z0talk is a separate authoring tool. It never runs a native executable.
#[path = "../playground/preview.rs"]
mod playground;
#[path = "mod.rs"]
mod talk;
use std::{
    env, fs,
    io::{Read, Write},
    process::ExitCode,
};

fn run() -> Result<(), String> {
    let mut args = env::args().skip(1);
    let mut previous = String::new();
    let mut output = None;
    let mut request = Vec::new();
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "-h" | "--help" => {
                println!("z0talk [--edit existing.z0] [--out new.z0] \"Count down from five and say Go!\"\nWithout --out, prints the generated Z3R0 source.");
                return Ok(());
            }
            "--edit" => {
                let path = args.next().ok_or("Give --edit a script to read.")?;
                fs::File::open(&path)
                    .and_then(|f| f.take(4097).read_to_string(&mut previous))
                    .map_err(|e| e.to_string())?;
                playground::preview(&previous)?;
            }
            "--out" => output = Some(args.next().ok_or("Give --out a new .z0 filename.")?),
            _ if arg.starts_with("--") => return Err("Unknown option. Try z0talk --help.".into()),
            _ => request.push(arg),
        }
    }
    let src = talk::write(&request.join(" "), &previous)?;
    playground::preview(&src)?;
    z3r0::compile_z0_sys_to_pe64(&src)?;
    if let Some(path) = output {
        if !path.ends_with(".z0") {
            return Err("Save your code as a .z0 file.".into());
        }
        let mut file = fs::OpenOptions::new()
            .create_new(true)
            .write(true)
            .open(&path)
            .map_err(|e| format!("{path}: {e}"))?;
        writeln!(file, "{src}").map_err(|e| e.to_string())?;
    } else {
        println!("{src}");
    }
    Ok(())
}
fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("z0talk: {e}");
            ExitCode::FAILURE
        }
    }
}
