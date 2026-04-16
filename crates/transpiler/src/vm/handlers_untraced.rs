use std::{array, thread::sleep, time::Duration};

use crate::vm::{get_dispatch, move_next, Cpu, InstructionHandler, DISPATCH};

pub(super) unsafe extern "C" fn illegal(cpu: &mut Cpu, mut pc: *const u8) -> (*const u8, *const u8) {
    panic!("Illegal instruction");
}

pub(super) unsafe extern "C" fn addi(cpu: &mut Cpu, mut pc: *const u8) -> (*const u8, *const u8) {
    let instr = unsafe { &*pc.cast::<crate::transpile::llr::Instruction>() };

    // println!("  imm  : 0x{:08x}", instr.imm);
    // println!("  rs1  : 0x{:02x}", instr.rs1);
    // println!("  rd   : 0x{:02x}", instr.rd);
    // println!("  rs1_v: 0x{:08x}", cpu.regs[instr.rs1 as usize]);

    *unsafe { cpu.regs.get_unchecked_mut(instr.rd as usize) } = 
        cpu.regs.get_unchecked(instr.rs1 as usize).wrapping_add(instr.imm);

    // println!("  rd_v : 0x{:08x}", cpu.regs[instr.rd as usize]);

    unsafe { move_next(pc) }
}

pub(super) unsafe extern "C" fn srli(cpu: &mut Cpu, mut pc: *const u8) -> (*const u8, *const u8) {
    let instr = unsafe { &*pc.cast::<crate::transpile::llr::Instruction>() };

    // println!("  imm  : 0x{:08x}", instr.imm);
    // println!("  rs1  : 0x{:02x}", instr.rs1);
    // println!("  rd   : 0x{:02x}", instr.rd);
    // println!("  rs1_v: 0x{:08x}", cpu.regs[instr.rs1 as usize]);

    debug_assert!(instr.imm & !0b11111 == 0, "The transpiler should've cleaned that.");

    unsafe { 
        cpu.reg_set(instr.rd, 
            *cpu.reg(instr.rs1) >> instr.imm
        );
    }; 

    // println!("  rd_v : 0x{:08x}", cpu.regs[instr.rd as usize]);

    move_next(pc)
}

pub(super) unsafe extern "C" fn slli(cpu: &mut Cpu, mut pc: *const u8) -> (*const u8, *const u8) {
    let instr = unsafe { &*pc.cast::<crate::transpile::llr::Instruction>() };

    // println!("  imm  : 0x{:08x}", instr.imm);
    // println!("  rs1  : 0x{:02x}", instr.rs1);
    // println!("  rd   : 0x{:02x}", instr.rd);
    // println!("  rs1_v: 0x{:08x}", cpu.regs[instr.rs1 as usize]);

    debug_assert!(instr.imm & !0b11111 == 0, "The transpiler should've cleaned that.");

    unsafe { 
        cpu.reg_set(instr.rd, 
            *cpu.reg(instr.rs1) << instr.imm
        );
    }; 

    // println!("  rd_v : 0x{:08x}", cpu.regs[instr.rd as usize]);

    move_next(pc)
}

pub(super) unsafe extern "C" fn andi(cpu: &mut Cpu, mut pc: *const u8) -> (*const u8, *const u8) {
    let instr = unsafe { &*pc.cast::<crate::transpile::llr::Instruction>() };

    // println!("  rs1  : 0x{:02x}", instr.rs1);
    // println!("  rs2  : 0x{:02x}", instr.rs2);
    // println!("  rd   : 0x{:02x}", instr.rd);
    // println!("  rs1_v: 0x{:08x}", cpu.regs[instr.rs1 as usize]);
    // println!("  rs2_v: 0x{:08x}", cpu.regs[instr.rs2 as usize]);

    unsafe {
        cpu.reg_set(
            instr.rd,
            *cpu.reg(instr.rs1) & instr.imm);
    }

    // println!("  rd_v : 0x{:08x}", cpu.regs[instr.rd as usize]);

    unsafe { move_next(pc) }
}

pub(super) unsafe extern "C" fn add(cpu: &mut Cpu, mut pc: *const u8) -> (*const u8, *const u8) {
    let instr = unsafe { &*pc.cast::<crate::transpile::llr::Instruction>() };

    // println!("  rs1  : 0x{:02x}", instr.rs1);
    // println!("  rs2  : 0x{:02x}", instr.rs2);
    // println!("  rd   : 0x{:02x}", instr.rd);
    // println!("  rs1_v: 0x{:08x}", cpu.regs[instr.rs1 as usize]);
    // println!("  rs2_v: 0x{:08x}", cpu.regs[instr.rs2 as usize]);

    unsafe {
        *cpu.regs.get_unchecked_mut(instr.rd as usize) = 
            cpu.regs.get_unchecked(instr.rs1 as usize).wrapping_add(*cpu.regs.get_unchecked(instr.rs2 as usize));
    }

    // println!("  rd_v : 0x{:08x}", cpu.regs[instr.rd as usize]);

    unsafe { move_next(pc) }
}

pub(super) unsafe extern "C" fn sub(cpu: &mut Cpu, mut pc: *const u8) -> (*const u8, *const u8) {
    let instr = unsafe { &*pc.cast::<crate::transpile::llr::Instruction>() };

    // println!("  rs1  : 0x{:02x}", instr.rs1);
    // println!("  rs2  : 0x{:02x}", instr.rs2);
    // println!("  rd   : 0x{:02x}", instr.rd);
    // println!("  rs1_v: 0x{:08x}", cpu.regs[instr.rs1 as usize]);
    // println!("  rs2_v: 0x{:08x}", cpu.regs[instr.rs2 as usize]);

    unsafe {
        cpu.reg_set(
            instr.rd, 
            cpu.reg(instr.rs1).wrapping_sub(*cpu.reg(instr.rs2))
        );
    }

    // println!("  rd_v : 0x{:08x}", cpu.regs[instr.rd as usize]);

    unsafe { move_next(pc) }
}

pub(super) unsafe extern "C" fn mul(cpu: &mut Cpu, mut pc: *const u8) -> (*const u8, *const u8) {
    let instr = unsafe { &*pc.cast::<crate::transpile::llr::Instruction>() };

    // println!("  rs1  : 0x{:02x}", instr.rs1);
    // println!("  rs2  : 0x{:02x}", instr.rs2);
    // println!("  rd   : 0x{:02x}", instr.rd);
    // println!("  rs1_v: 0x{:08x}", cpu.regs[instr.rs1 as usize]);
    // println!("  rs2_v: 0x{:08x}", cpu.regs[instr.rs2 as usize]);

    unsafe {
        cpu.reg_set(
            instr.rd, 
            (*cpu.reg(instr.rs1) as i32).wrapping_mul(*cpu.reg(instr.rs2) as i32) as u32
        );
    }

    // println!("  rd_v : 0x{:08x}", cpu.regs[instr.rd as usize]);

    unsafe { move_next(pc) }
}

pub(super) unsafe extern "C" fn mulhu(cpu: &mut Cpu, mut pc: *const u8) -> (*const u8, *const u8) {
    let instr = unsafe { &*pc.cast::<crate::transpile::llr::Instruction>() };

    // println!("  rs1  : 0x{:02x}", instr.rs1);
    // println!("  rs2  : 0x{:02x}", instr.rs2);
    // println!("  rd   : 0x{:02x}", instr.rd);
    // println!("  rs1_v: 0x{:08x}", cpu.regs[instr.rs1 as usize]);
    // println!("  rs2_v: 0x{:08x}", cpu.regs[instr.rs2 as usize]);

    unsafe {
        cpu.reg_set(
            instr.rd, 
            ((*cpu.reg(instr.rs1) as u64).wrapping_mul(*cpu.reg(instr.rs2) as u64) >> 32) as u32
        );
    }

    // println!("  rd_v : 0x{:08x}", cpu.regs[instr.rd as usize]);

    unsafe { move_next(pc) }
}

pub(super) unsafe extern "C" fn auipc(cpu: &mut Cpu, mut pc: *const u8) -> (*const u8, *const u8) {

    let instr = unsafe { &*pc.cast::<crate::transpile::llr::Instruction>() };
    let vpc = pc.addr() - cpu.host_memory_start.addr();


    // println!("  imm  : 0x{:08x}, {}(U) {}(s)", instr.imm, instr.imm, instr.imm as i32);
    // println!("  pc   : 0x{:08x}", vpc);
    // println!("  rd   : 0x{:02x}", instr.rd);

    cpu.reg_set(instr.rd, vpc as u32 + (instr.imm <<12));

    // println!("  rd_v : 0x{:08x}", cpu.regs[instr.rd as usize]);


    unsafe { move_next(pc) }
}

pub(super) unsafe extern "C" fn beq(cpu: &mut Cpu, mut pc: *const u8) -> (*const u8, *const u8) {
    let instr = unsafe { &*pc.cast::<crate::transpile::llr::Instruction>() };


    // println!("  rs1  : 0x{:02x}", instr.rs1);
    // println!("  rs2  : 0x{:02x}", instr.rs2);
    // println!("  rs1_v: 0x{:08x}", cpu.regs[instr.rs1 as usize]);
    // println!("  rs2_v: 0x{:08x}", cpu.regs[instr.rs2 as usize]);
    // println!("  imm: 0x{:08x}", instr.imm);

    match cpu.reg(instr.rs1) == cpu.reg(instr.rs2) {
        true => {
            let vpc = pc.addr() - cpu.host_memory_start.addr();
            // println!("  pc : 0x{:08x}", vpc);

            let addr = ((pc.addr() - cpu.host_memory_start.addr()) as u32).wrapping_add(instr.imm);

            // println!("  a1 : 0x{:08x}", addr);

            let addr = cpu.host_memory_start.add(addr as usize);

            
            // println!("  a2 : 0x{:08x}", addr as usize);

            // pc = pc.add(instr.imm as usize);
            pc = addr;
            // println!("  *pc: 0x{:08x}", pc.addr());
            get_dispatch(pc)
        }
        false => {
            move_next(pc)
        }
    }
}

pub(super) unsafe extern "C" fn bne(cpu: &mut Cpu, mut pc: *const u8) -> (*const u8, *const u8) {
    let instr = unsafe { &*pc.cast::<crate::transpile::llr::Instruction>() };


    // println!("  rs1  : 0x{:02x}", instr.rs1);
    // println!("  rs2  : 0x{:02x}", instr.rs2);
    // println!("  rs1_v: 0x{:08x}", cpu.regs[instr.rs1 as usize]);
    // println!("  rs2_v: 0x{:08x}", cpu.regs[instr.rs2 as usize]);
    // println!("  imm: 0x{:08x}", instr.imm);

    match cpu.reg(instr.rs1) != cpu.reg(instr.rs2) {
        true => {
            let vpc = pc.addr() - cpu.host_memory_start.addr();
            // println!("  pc : 0x{:08x}", vpc);

            let addr = ((pc.addr() - cpu.host_memory_start.addr()) as u32).wrapping_add(instr.imm);

            // println!("  a1 : 0x{:08x}", addr);

            let addr = cpu.host_memory_start.add(addr as usize);

            
            // println!("  a2 : 0x{:08x}", addr as usize);

            // pc = pc.add(instr.imm as usize);
            pc = addr;
            // println!("  *pc: 0x{:08x}", pc.addr());
            get_dispatch(pc)
        }
        false => {
            move_next(pc)
        }
    }
}

pub(super) unsafe extern "C" fn bltu(cpu: &mut Cpu, mut pc: *const u8) -> (*const u8, *const u8) {
    let instr = unsafe { &*pc.cast::<crate::transpile::llr::Instruction>() };


    // println!("  rs1  : 0x{:02x}", instr.rs1);
    // println!("  rs2  : 0x{:02x}", instr.rs2);
    // println!("  rs1_v: 0x{:08x}", cpu.regs[instr.rs1 as usize]);
    // println!("  rs2_v: 0x{:08x}", cpu.regs[instr.rs2 as usize]);
    // println!("  imm: 0x{:08x}", instr.imm);

    match cpu.reg(instr.rs1) < cpu.reg(instr.rs2) {
        true => {
            let vpc = pc.addr() - cpu.host_memory_start.addr();
            // println!("  pc : 0x{:08x}", vpc);

            let addr = ((pc.addr() - cpu.host_memory_start.addr()) as u32).wrapping_add(instr.imm);

            // println!("  a1 : 0x{:08x}", addr);

            let addr = cpu.host_memory_start.add(addr as usize);

            
            // println!("  a2 : 0x{:08x}", addr as usize);

            // pc = pc.add(instr.imm as usize);
            pc = addr;
            // println!("  *pc: 0x{:08x}", pc.addr());
            get_dispatch(pc)
        }
        false => {
            move_next(pc)
        }
    }
}

pub(super) unsafe extern "C" fn bgeu(cpu: &mut Cpu, mut pc: *const u8) -> (*const u8, *const u8) {
    let instr = unsafe { &*pc.cast::<crate::transpile::llr::Instruction>() };


    // println!("  rs1  : 0x{:02x}", instr.rs1);
    // println!("  rs2  : 0x{:02x}", instr.rs2);
    // println!("  rs1_v: 0x{:08x}", cpu.regs[instr.rs1 as usize]);
    // println!("  rs2_v: 0x{:08x}", cpu.regs[instr.rs2 as usize]);
    // println!("  imm: 0x{:08x}", instr.imm);

    match cpu.reg(instr.rs1) >= cpu.reg(instr.rs2) {
        true => {
            let vpc = pc.addr() - cpu.host_memory_start.addr();
            // println!("  pc : 0x{:08x}", vpc);

            let addr = ((pc.addr() - cpu.host_memory_start.addr()) as u32).wrapping_add(instr.imm);

            // println!("  tgt: 0x{:08x}", addr);

            let addr = cpu.host_memory_start.add(addr as usize);

            
            // println!("  a2 : 0x{:08x}", addr as usize);

            // pc = pc.add(instr.imm as usize);
            // println!("  *pc: 0x{:08x}", pc.addr());
            pc = addr;
            // println!("  *pc: 0x{:08x}", pc.addr());
            get_dispatch(pc)
        }
        false => {
            move_next(pc)
        }
    }
}

pub(super) unsafe extern "C" fn jal(cpu: &mut Cpu, mut pc: *const u8) -> (*const u8, *const u8) {
    let instr = unsafe { &*pc.cast::<crate::transpile::llr::Instruction>() };
    let vpc = pc.addr() - cpu.host_memory_start.addr();

    // println!("  imm  : 0x{:08x}", instr.imm);
    // println!("  pc   : 0x{:02x}", vpc);

    let addr = instr.imm.wrapping_add(vpc as u32);
    let vpc = pc.addr() - cpu.host_memory_start.addr();

    cpu.reg_set(instr.rd, vpc as u32 + 8);

    // println!("  rd_v : 0x{:08x}", unsafe { cpu.reg(instr.rd) });
    // println!("  addr : 0x{:08x}", addr);

    let next_pc = unsafe { cpu.host_memory_start.add(addr as usize) };
    let next_fn = unsafe { DISPATCH.get_unchecked(*next_pc as usize) };
    (next_pc, next_fn as *const _ as *const _)
}

pub(super) unsafe extern "C" fn jalr(cpu: &mut Cpu, mut pc: *const u8) -> (*const u8, *const u8) {
    let instr = unsafe { &*pc.cast::<crate::transpile::llr::Instruction>() };

    // println!("  imm  : 0x{:08x}, {}(U) {}(s)", instr.imm, instr.imm, instr.imm as i32);
    // println!("  rs1  : 0x{:02x}", instr.rs1);
    // // println!("  pc   : 0x{:02x}", cpu.pc);
    // println!("  rs1_v: 0x{:08x}", cpu.regs[instr.rs1 as usize]);

    let addr = instr.imm.wrapping_add(cpu.regs.get_unchecked(instr.rs1 as usize) & !1);

    let vpc = pc.addr() - cpu.host_memory_start.addr();

    cpu.reg_set(instr.rd, vpc as u32 + 8);

    // println!("  rd_v : 0x{:08x}", unsafe { cpu.reg(instr.rd) });
    // println!("  addr : 0x{:08x}", addr);

    let next_pc = unsafe { cpu.host_memory_start.add(addr as usize) };
    let next_fn = unsafe { DISPATCH.get_unchecked(*next_pc as usize) };
    (next_pc, next_fn as *const _ as *const _)
}

pub(super) unsafe extern "C" fn lui(cpu: &mut Cpu, mut pc: *const u8) -> (*const u8, *const u8) {
    let instr = unsafe { &*pc.cast::<crate::transpile::llr::Instruction>() };

    // println!("  imm  : 0x{:08x}", instr.imm);

    unsafe { cpu.reg_set(instr.rd, instr.imm << 12) };

    // println!("  rd_v : 0x{:08x}", unsafe { cpu.reg(instr.rd) });

    unsafe { move_next(pc) }
}

pub(super) unsafe extern "C" fn sw(cpu: &mut Cpu, mut pc: *const u8) -> (*const u8, *const u8) {
    let instr = unsafe { &*pc.cast::<crate::transpile::llr::Instruction>() };

    // println!("  imm  : 0x{:08x}", instr.imm);
    // println!("  rs1  : 0x{:02x}", instr.rs1);
    // println!("  rs2  : 0x{:02x}", instr.rs2);
    // println!("  rs1_v: 0x{:08x}", cpu.regs[instr.rs1 as usize]);
    // println!("  rs2_v: 0x{:08x}", cpu.regs[instr.rs2 as usize]);

    let addr = instr.imm.wrapping_add(*unsafe { cpu.reg(instr.rs1) }) as usize;

    // println!("  addr : 0x{:08x}", addr);

    cpu.periphery.mem_w32(addr, *unsafe { cpu.reg(instr.rs2) });

    // println!("  memw : 0x{:08x}", addr & !0b11);
    // println!("  memwv: 0x{:08x}", cpu.periphery.mem_r32(addr & !0b11));

    unsafe { move_next(pc) }
}

pub(super) unsafe extern "C" fn sb(cpu: &mut Cpu, mut pc: *const u8) -> (*const u8, *const u8) {
    let instr = unsafe { &*pc.cast::<crate::transpile::llr::Instruction>() };

    // println!("  imm  : 0x{:08x}", instr.imm);
    // println!("  rs1  : 0x{:02x}", instr.rs1);
    // println!("  rs2  : 0x{:02x}", instr.rs2);
    // println!("  rs1_v: 0x{:08x}", cpu.regs[instr.rs1 as usize]);
    // println!("  rs2_v: 0x{:08x}", cpu.regs[instr.rs2 as usize]);

    let addr = instr.imm.wrapping_add(*unsafe { cpu.reg(instr.rs1) }) as usize;

    // println!("  addr : 0x{:08x}", addr);

    cpu.periphery.mem_w8(addr, *unsafe { cpu.reg(instr.rs2) } as u8);

    // println!("  memw : 0x{:08x}", addr & !0b11);
    // println!("  memwv: 0x{:08x}", cpu.periphery.mem_r32(addr & !0b11));

    unsafe { move_next(pc) }
}

pub(super) unsafe extern "C" fn lw(cpu: &mut Cpu, mut pc: *const u8) -> (*const u8, *const u8) {
    let instr = unsafe { &*pc.cast::<crate::transpile::llr::Instruction>() };

    // println!("  imm  : 0x{:08x}", instr.imm);
    // println!("  rs1  : 0x{:02x}", instr.rs1);
    // println!("  rs2  : 0x{:02x}", instr.rs2);
    // println!("  rs1_v: 0x{:08x}", cpu.regs[instr.rs1 as usize]);
    // println!("  rs2_v: 0x{:08x}", cpu.regs[instr.rs2 as usize]);

    let addr = instr.imm.wrapping_add(*unsafe { cpu.reg(instr.rs1) }) as usize;

    // println!("  addr : 0x{:08x}", addr);

    cpu.reg_set(instr.rd, *cpu.periphery.mem_r32(addr));

    // println!("  memw : 0x{:08x}", addr & !0b11);
    // println!("  memwv: 0x{:08x}", cpu.periphery.mem_r32(addr & !0b11));

    unsafe { move_next(pc) }
}

pub(super) unsafe extern "C" fn lbu(cpu: &mut Cpu, mut pc: *const u8) -> (*const u8, *const u8) {
    let instr = unsafe { &*pc.cast::<crate::transpile::llr::Instruction>() };

    // println!("  imm  : 0x{:08x}", instr.imm);
    // println!("  rs1  : 0x{:02x}", instr.rs1);
    // println!("  rs2  : 0x{:02x}", instr.rs2);
    // println!("  rs1_v: 0x{:08x}", cpu.regs[instr.rs1 as usize]);
    // println!("  rs2_v: 0x{:08x}", cpu.regs[instr.rs2 as usize]);

    let addr = instr.imm.wrapping_add(*unsafe { cpu.reg(instr.rs1) }) as usize;

    // println!("  addr : 0x{:08x}", addr);

    cpu.reg_set(instr.rd, crate::transpile::riscv::decode::zero_extend_8(*cpu.periphery.mem_r8(addr) as u32));

    // println!("  memw : 0x{:08x}", addr & !0b11);
    // println!("  memwv: 0x{:08x}", cpu.periphery.mem_r32(addr & !0b11));

    unsafe { move_next(pc) }
}

// ecall
pub(super) unsafe extern "C" fn ecall(cpu: &mut Cpu, mut pc: *const u8) -> (*const u8, *const u8) {
    let instr = unsafe { &*pc.cast::<crate::transpile::llr::Instruction>() };

    // println!("  imm  : 0x{:08x}", instr.imm);
    // println!("  rs1  : 0x{:02x}", instr.rs1);
    // println!("  rs2  : 0x{:02x}", instr.rs2);
    // println!("  rs1_v: 0x{:08x}", cpu.regs[instr.rs1 as usize]);
    // println!("  rs2_v: 0x{:08x}", cpu.regs[instr.rs2 as usize]);

    match cpu.regs[17] {
        1 => {
            // exit
            println!("Exit called");
            println!("Exit code: {}", cpu.regs[10]);
            println!("Final val: 0x{:08x}", cpu.regs[11]);
            std::process::exit(0);
        }
        _ => {
            panic!("Unknown ecall {}", cpu.regs[17]);
        }
    }

    unsafe { move_next(pc) }
}


pub(super) unsafe extern "C" fn non_determinism(cpu: &mut Cpu, mut pc: *const u8) -> (*const u8, *const u8) {
    let instr = unsafe { &*pc.cast::<crate::transpile::llr::Instruction>() };

    // println!("  imm  : 0x{:08x}", instr.imm);
    // println!("  rs1  : 0x{:02x}", instr.rs1);
    // println!("  rs1_v: 0x{:08x}", cpu.regs[instr.rs1 as usize]);

    // We ignore reads, since the oracle isn't really an oracle yet.
    let read_val = cpu.periphery.oracle.read();

    unsafe { cpu.reg_set(instr.rd, read_val) };

    // println!("  rd_v : 0x{:08x}", unsafe { cpu.reg(instr.rd) });

    unsafe { move_next(pc) }
}

pub(super) unsafe extern "C" fn delegation(cpu: &mut Cpu, mut pc: *const u8) -> (*const u8, *const u8) {
    use std::hint::black_box;
    use std::time::Instant;

    #[inline(always)]
    fn g(v: &mut [u32; 16], a: usize, b: usize, c: usize, d: usize, x: u32, y: u32) {
        // BLAKE-32 rotation pattern: 16, 12, 8, 7
        v[a] = v[a].wrapping_add(v[b]).wrapping_add(x);
        v[d] = (v[d] ^ v[a]).rotate_right(16);
        v[c] = v[c].wrapping_add(v[d]);
        v[b] = (v[b] ^ v[c]).rotate_right(12);
        v[a] = v[a].wrapping_add(v[b]).wrapping_add(y);
        v[d] = (v[d] ^ v[a]).rotate_right(8);
        v[c] = v[c].wrapping_add(v[d]);
        v[b] = (v[b] ^ v[c]).rotate_right(7);
    }

    #[inline(never)]
    pub fn blake256_single_round(v: &mut [u32; 16], m: &[u32; 16]) {
        // Column step (G applied 4 times)
        g(v, 0, 4,  8, 12, m[0],  m[1]);
        g(v, 1, 5,  9, 13, m[2],  m[3]);
        g(v, 2, 6, 10, 14, m[4],  m[5]);
        g(v, 3, 7, 11, 15, m[6],  m[7]);

        // Diagonal step (G applied 4 times)
        g(v, 0, 5, 10, 15, m[8],  m[9]);
        g(v, 1, 6, 11, 12, m[10], m[11]);
        g(v, 2, 7,  8, 13, m[12], m[13]);
        g(v, 3, 4,  9, 14, m[14], m[15]);
    }

    let instr = unsafe { &*pc.cast::<crate::transpile::llr::Instruction>() };

    // println!("  imm  : 0x{:08x}", instr.imm);
    // println!("  rs1  : 0x{:02x}", instr.rs1);
    // println!("  rs1_v: 0x{:08x}", cpu.regs[instr.rs1 as usize]);

    // We ignore reads, since the oracle isn't really an oracle yet.
    // let read_val = cpu.periphery.oracle.read();

    // read registers first
    let x10 = cpu.regs[10];
    let x11 = cpu.regs[11];
    let x12 = cpu.regs[12];
    let x13 = cpu.regs[13];

    assert!(x10 % 128 == 0, "input pointer is unaligned");
    assert!(x11 % 4 == 0, "input pointer is unaligned");

    // self-check so that we do not touch ROM
    assert!(x10 >= 1 << 21);
    assert!(x11 >= 1 << 21);

    assert!(x10 != x11);

    let mut v = [0u32; 16];
    let p = cpu.periphery.memory.as_ptr().add(x10 as usize) as *const u32;
    for i in 0..16 {
        v[i] = std::ptr::read_unaligned(p.add(i));
    }

    let mut m = [0u32; 16];
    let p = cpu.periphery.memory.as_ptr().add(x11 as usize) as *const u32;
    for i in 0..16 {
        m[i] = std::ptr::read_unaligned(p.add(i));
    }

    for _ in 0..2 {
        blake256_single_round(&mut v, &m);
    }

    let p = cpu.periphery.memory.as_mut_ptr().add(x10 as usize) as *mut u32;
    for (i, v) in v.iter().enumerate() {
        p.add(i).write(*v)
    }

    // unsafe { cpu.reg_set(instr.rd, read_val) };

    // println!("  rd_v : 0x{:08x}", unsafe { cpu.reg(instr.rd) });

    unsafe { move_next(pc) }
}
