#![no_std]

#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    loop {}
}

// All kernels require disjoint src and dst buffers of n bytes with 0 <= n <= i64::MAX / 255.
#[no_mangle]
pub unsafe extern "C" fn byte_sum(src: *const u8, _dst: *mut u8, n: i64) -> i64 {
    let mut total: i64 = 0;
    for &x in core::slice::from_raw_parts(src, n as usize) {
        total += x as i64;
    }
    total
}

#[no_mangle]
pub unsafe extern "C" fn smooth(src: *const u8, dst: *mut u8, n: i64) -> i64 {
    let mut state: i64 = 0;
    for (i, &x) in core::slice::from_raw_parts(src, n as usize)
        .iter()
        .enumerate()
    {
        state = (state * 7 + x as i64) / 8;
        *dst.add(i) = state as u8;
    }
    n
}

#[no_mangle]
pub unsafe extern "C" fn compact(src: *const u8, dst: *mut u8, n: i64) -> i64 {
    let mut k = 0;
    for &x in core::slice::from_raw_parts(src, n as usize) {
        if x < 32 && x != 9 && x != 10 {
            continue;
        }
        *dst.add(k) = x.to_ascii_uppercase();
        k += 1;
    }
    k as i64
}
