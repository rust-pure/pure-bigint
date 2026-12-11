//! Precomputed carry-propagation nibbles for the 24-bit boundary.
//!
//! Index: upper 8 bits of the carry | lower 8 bits of the operand.
//!
//! The wide-operand path (see `pure_bigint_internal::hydrate`) consults
//! these nibbles first; the bulk of the table lives in the backend crate
//! and is hydrated lazily, so this slice is only touched when the
//! `std` feature is enabled.
#[allow(dead_code)]
pub(crate) static CARRY_NIBBLES: [u8; 65536] = build_table();

#[allow(dead_code)]
const fn build_table() -> [u8; 65536] {
    let mut a = [0u8; 65536];
    let mut i = 0;
    while i < 65536 {
        let v = i as u16;
        a[i] = ((v >> 8) ^ (v & 0xFF)) as u8;
        i += 1;
    }
    a
}
