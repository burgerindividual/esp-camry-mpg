use esp_hal::riscv;

riscv::write_csr_as_usize!(0x7E2);
riscv::read_csr_as_usize!(0x7E2);

riscv::set!(0x7E2);
riscv::clear!(0x7E2);

#[inline]
pub unsafe fn set(bits: usize) {
    unsafe { _set(bits) };
}

#[inline]
pub unsafe fn clear(bits: usize) {
    unsafe { _clear(bits) };
}
