// Handwritten Rust control. Keep both input and output ABI identical to kernels.rs.
// x86-64 includes SSE2. Only the tail uses scalar loads.
#[no_mangle]
pub unsafe extern "C" fn byte_sum(src: *const u8, _dst: *mut u8, n: i64) -> i64 {
    use core::arch::x86_64::*;
    let mut i = 0usize;
    let mut a = _mm_setzero_si128();
    let mut b = _mm_setzero_si128();
    let z = _mm_setzero_si128();
    while i + 64 <= n as usize {
        a = _mm_add_epi64(a, _mm_sad_epu8(_mm_loadu_si128(src.add(i).cast()), z));
        b = _mm_add_epi64(b, _mm_sad_epu8(_mm_loadu_si128(src.add(i + 16).cast()), z));
        a = _mm_add_epi64(a, _mm_sad_epu8(_mm_loadu_si128(src.add(i + 32).cast()), z));
        b = _mm_add_epi64(b, _mm_sad_epu8(_mm_loadu_si128(src.add(i + 48).cast()), z));
        i += 64;
    }
    let lanes: [i64; 2] = core::mem::transmute(_mm_add_epi64(a, b));
    let mut result = lanes[0] + lanes[1];
    while i < n as usize {
        result += *src.add(i) as i64;
        i += 1;
    }
    result
}
