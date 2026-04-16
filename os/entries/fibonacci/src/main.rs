#![no_std]
#![no_main]

#[unsafe(no_mangle)]
fn _start() {
    kernel::syscals::exit(0, 42);
}

// Provide a panic handler for no_std RISC-V target that just traps.
#[cfg(target_arch = "riscv32")]
#[panic_handler]
fn panic(_info: &core::panic::PanicInfo) -> ! {
    kernel::syscals::trap();
    // unsafe { core::arch::asm!("ebreak"); }
    // loop {}
}
