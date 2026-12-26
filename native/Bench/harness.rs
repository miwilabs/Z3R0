use std::{ffi::CString, os::windows::ffi::OsStrExt, time::Instant};
type Kernel = unsafe extern "C" fn(*const u8, *mut u8, i64) -> i64;
#[link(name = "kernel32")]
extern "system" {
    fn LoadLibraryW(path: *const u16) -> usize;
    fn GetProcAddress(module: usize, name: *const i8) -> usize;
}

fn load(file: &str) -> usize {
    let path = std::env::current_exe().unwrap().with_file_name(file);
    let wide: Vec<u16> = path.as_os_str().encode_wide().chain(Some(0)).collect();
    let module = unsafe { LoadLibraryW(wide.as_ptr()) };
    assert_ne!(
        module,
        0,
        "loading {file} failed: {}",
        std::io::Error::last_os_error()
    );
    module
}

fn lookup(module: usize, name: &str) -> Kernel {
    let cname = CString::new(name).unwrap();
    let addr = unsafe { GetProcAddress(module, cname.as_ptr()) };
    assert_ne!(addr, 0, "missing symbol {name}");
    unsafe { std::mem::transmute::<usize, Kernel>(addr) }
}

fn input(seed: u32, n: usize) -> Vec<u8> {
    let mut x = seed;
    (0..n)
        .map(|_| {
            x = x.wrapping_mul(1664525).wrapping_add(1013904223);
            (x >> 24) as u8
        })
        .collect()
}

fn oracle(name: &str, src: &[u8]) -> (i64, Vec<u8>) {
    match name {
        "byte_sum" => (src.iter().map(|&x| i64::from(x)).sum(), vec![]),
        "smooth" => {
            let mut state = 0u16;
            let data = src
                .iter()
                .map(|&x| {
                    state = (state * 7 + x as u16) >> 3;
                    state as u8
                })
                .collect();
            (src.len() as i64, data)
        }
        "compact" => {
            let data: Vec<u8> = src
                .iter()
                .copied()
                .filter(|c| matches!(c, 9 | 10 | 32..=255))
                .map(|x| if (97..=122).contains(&x) { x - 32 } else { x })
                .collect();
            (data.len() as i64, data)
        }
        _ => unreachable!(),
    }
}

fn checked_call(kernel: Kernel, name: &str, src: &[u8], count: i64, data: &[u8]) {
    let saved = src.to_vec();
    let mut dst = vec![0xb7; src.len() + 128];
    let mut wanted = dst.clone();
    wanted[64..64 + data.len()].copy_from_slice(data);
    let result = unsafe { kernel(src.as_ptr(), dst.as_mut_ptr().add(64), src.len() as i64) };
    assert_eq!(result, count, "wrong return value in {name}");
    assert!(dst == wanted, "output or guard mismatch in {name}");
    assert!(src == saved, "source corruption in {name}");
}

fn run(kernel: Kernel, src: &[u8], dst: &mut [u8], calls: usize, expected: i64) -> u128 {
    let mut aggregate = 0i64;
    let start = Instant::now();
    for _ in 0..calls {
        aggregate += unsafe { kernel(src.as_ptr(), dst.as_mut_ptr(), src.len() as i64) };
    }
    let elapsed = start.elapsed().as_nanos();
    assert_eq!(aggregate, expected * calls as i64);
    elapsed
}

fn main() {
    let libs = [load("kernels-z.dll"), load("kernels-r.dll")];
    let mut checks = 0;
    println!("kernel,seed,language,round,bytes,calls,elapsed_ns,result");
    for name in ["byte_sum", "smooth", "compact"] {
        let kernels = libs.map(|lib| lookup(lib, name));
        for seed in [42, 137, 256] {
            let src = input(seed, 131072);
            let corpus = (0..=255u8).collect::<Vec<_>>();
            for slice in [
                &src[..0],
                &src[..1],
                &src[..7],
                &src[..31],
                &src[..32],
                &src[..4097],
                &corpus,
                &src[..],
            ] {
                let (count, data) = oracle(name, slice);
                for &k in &kernels {
                    checked_call(k, name, slice, count, &data);
                    checks += 1;
                }
            }
            // Exercise misaligned starts and every possible short SIMD tail length.
            for offset in 0..16 {
                for n in 0..256 {
                    let slice = &src[offset..offset + n];
                    let (count, data) = oracle(name, slice);
                    for &k in &kernels {
                        checked_call(k, name, slice, count, &data);
                        checks += 1;
                    }
                }
            }
            if name == "byte_sum" {
                // Total exceeds u32::MAX. A too-narrow accumulator must fail.
                let large = vec![255u8; (1 << 24) + 70000 + seed as usize];
                for &k in &kernels {
                    checked_call(k, name, &large, 255 * large.len() as i64, &[]);
                    checks += 1;
                }
            }
            let (count, data) = oracle(name, &src);
            let mut dst = vec![0xb7; src.len()];
            for &k in &kernels {
                run(k, &src, &mut dst, 4, count);
            }
            const CALLS: usize = 64;
            for round in 0..8 {
                for idx in [round % 2, 1 - round % 2] {
                    dst.fill(0xb7);
                    let ns = run(kernels[idx], &src, &mut dst, CALLS, count);
                    assert!(dst[..data.len()] == *data);
                    assert!(dst[data.len()..].iter().all(|x| *x == 0xb7));
                    let lang = ["Z3R0", "Rust"][idx];
                    println!(
                        "{name},{seed},{lang},{round},{},{CALLS},{ns},{count}",
                        src.len()
                    );
                }
            }
        }
    }
    assert_eq!(checks, 73878);
    eprintln!("{checks} correctness checks passed");
}
