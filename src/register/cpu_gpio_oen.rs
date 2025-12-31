use esp_hal::riscv;

riscv::write_csr_as_usize!(0x803);
