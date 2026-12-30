//! Lazy, standalone browser writer. Candidate code must also pass the
//! existing script preview before the editor accepts a change.
#[path = "mod.rs"]
mod talk;

use std::cell::RefCell;
thread_local! {static BUFFER:RefCell<Vec<u8>>=const{RefCell::new(Vec::new())};}

#[no_mangle]
pub extern "C" fn reset() {
    BUFFER.with(|b| b.borrow_mut().clear());
}
#[no_mangle]
pub extern "C" fn push(byte: u8) {
    BUFFER.with(|b| {
        let mut b = b.borrow_mut();
        if b.len() <= 5120 {
            b.push(byte);
        }
    })
}
#[no_mangle]
pub extern "C" fn write_code(prompt_len: usize) -> i32 {
    BUFFER.with(|b| {
        let mut data = b.borrow_mut();
        let program = std::str::from_utf8(&data)
            .ok()
            .filter(|s| s.is_char_boundary(prompt_len))
            .ok_or("Try a shorter request.")
            .and_then(|s| {
                let (prompt, draft) = s.split_at(prompt_len);
                talk::write(prompt, draft)
            });
        let (sign, text) = match program {
            Ok(s) => (1, s),
            Err(msg) => (-1, msg.to_owned()),
        };
        *data = text.into_bytes();
        sign * data.len() as i32
    })
}
#[no_mangle]
pub extern "C" fn read(i: usize) -> u8 {
    BUFFER.with(|b| b.borrow().get(i).copied().unwrap_or(0))
}
