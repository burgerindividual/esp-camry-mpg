use esp_hal::riscv;

riscv::write_csr_as_usize!(0x7E1);

riscv::set!(0x7E1);
riscv::clear!(0x7E1);

#[inline]
pub unsafe fn set(bits: usize) {
    unsafe { _set(bits) };
}

#[inline]
pub unsafe fn clear(bits: usize) {
    unsafe { _clear(bits) };
}
