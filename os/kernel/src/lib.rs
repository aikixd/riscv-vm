#![cfg_attr(target_arch = "riscv32", no_std)]

pub fn add(left: u64, right: u64) -> u64 {
    left + right
}

/// syscals for riscv
#[cfg(target_arch = "riscv32")]
pub mod syscals {
    use core::arch::asm;

    const SYSCALL_EXIT: usize = 0x01;
    const SYSCALL_TRAP: usize = 0x02;

    pub fn exit(code: i32, ret: u32) -> ! {
        unsafe {
            asm!(
                "mv a0, {0}",
                "mv a1, {1}",
                "li a7, {2}", // syscall number for exit
                "ecall",
                in(reg) code,
                in(reg) ret,
                const SYSCALL_EXIT,
                options(noreturn)
            );
        }
    }

    pub fn trap() -> ! {
        unsafe {
            asm!(
                "li a7, {0}", // syscall number for trap
                "ecall",
                const SYSCALL_TRAP,
                options(noreturn)
            );
        }
    }
}

#[cfg(not(target_arch = "riscv32"))]
mod syscals {
    #[allow(dead_code)]
    pub fn exit(code: i32) -> ! {
        panic!(
            "syscals::exit is only available on RISC-V targets (attempted to exit with code {})",
            code
        );
    }
}
