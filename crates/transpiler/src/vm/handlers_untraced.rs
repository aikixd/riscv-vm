use crate::vm::{move_next, Cpu, InstructionHandler, DISPATCH};

pub(super) unsafe extern "C" fn illegal(cpu: &mut Cpu, mut pc: *const u8) -> (*const u8, *const u8) {
    panic!("Illegal instruction");
}

pub(super) unsafe extern "C" fn addi(cpu: &mut Cpu, mut pc: *const u8) -> (*const u8, *const u8) {
    let instr = unsafe { &*pc.cast::<crate::transpile::llr::Instruction>() };

    println!("  imm  : 0x{:08x}", instr.imm);
    println!("  rs1  : 0x{:02x}", instr.rs1);
    println!("  rd   : 0x{:02x}", instr.rd);
    println!("  rs1_v: 0x{:08x}", cpu.regs[instr.rs1 as usize]);

    *unsafe { cpu.regs.get_unchecked_mut(instr.rd as usize) } = 
        cpu.regs.get_unchecked(instr.rs1 as usize).wrapping_add(instr.imm);

    println!("  rd_v : 0x{:08x}", cpu.regs[instr.rd as usize]);

    unsafe { move_next(pc) }
}

pub(super) unsafe extern "C" fn srli(cpu: &mut Cpu, mut pc: *const u8) -> (*const u8, *const u8) {
    let instr = unsafe { &*pc.cast::<crate::transpile::llr::Instruction>() };

    println!("  imm  : 0x{:08x}", instr.imm);
    println!("  rs1  : 0x{:02x}", instr.rs1);
    println!("  rd   : 0x{:02x}", instr.rd);
    println!("  rs1_v: 0x{:08x}", cpu.regs[instr.rs1 as usize]);

    unsafe { 
        cpu.reg_set(instr.rd, 
            *cpu.reg(instr.rs1) >> instr.imm
        );
    }; 

    println!("  rd_v : 0x{:08x}", cpu.regs[instr.rd as usize]);

    move_next(pc)
}

pub(super) unsafe extern "C" fn add(cpu: &mut Cpu, mut pc: *const u8) -> (*const u8, *const u8) {
    let instr = unsafe { &*pc.cast::<crate::transpile::llr::Instruction>() };

    println!("  rs1  : 0x{:02x}", instr.rs1);
    println!("  rs2  : 0x{:02x}", instr.rs2);
    println!("  rd   : 0x{:02x}", instr.rd);
    println!("  rs1_v: 0x{:08x}", cpu.regs[instr.rs1 as usize]);
    println!("  rs2_v: 0x{:08x}", cpu.regs[instr.rs2 as usize]);

    unsafe {
        *cpu.regs.get_unchecked_mut(instr.rd as usize) = 
            cpu.regs.get_unchecked(instr.rs1 as usize).wrapping_add(*cpu.regs.get_unchecked(instr.rs2 as usize));
    }

    println!("  rd_v : 0x{:08x}", cpu.regs[instr.rd as usize]);

    unsafe { move_next(pc) }
}

pub(super) unsafe extern "C" fn sub(cpu: &mut Cpu, mut pc: *const u8) -> (*const u8, *const u8) {
    let instr = unsafe { &*pc.cast::<crate::transpile::llr::Instruction>() };

    println!("  rs1  : 0x{:02x}", instr.rs1);
    println!("  rs2  : 0x{:02x}", instr.rs2);
    println!("  rd   : 0x{:02x}", instr.rd);
    println!("  rs1_v: 0x{:08x}", cpu.regs[instr.rs1 as usize]);
    println!("  rs2_v: 0x{:08x}", cpu.regs[instr.rs2 as usize]);

    unsafe {
        cpu.reg_set(
            instr.rd, 
            cpu.reg(instr.rs1).wrapping_sub(*cpu.reg(instr.rs2))
        );
    }

    println!("  rd_v : 0x{:08x}", cpu.regs[instr.rd as usize]);

    unsafe { move_next(pc) }
}

pub(super) unsafe extern "C" fn auipc(cpu: &mut Cpu, mut pc: *const u8) -> (*const u8, *const u8) {

    let instr = unsafe { &*pc.cast::<crate::transpile::llr::Instruction>() };
    let vpc = pc.addr() - cpu.host_memory_start.addr();


    println!("  imm: 0x{:08x}", instr.imm);
    println!("  pc : 0x{:08x}", vpc);

    *unsafe { cpu.regs.get_unchecked_mut(instr.rd as usize) } = vpc as u32 + (instr.imm << 12);

    unsafe { move_next(pc) }
}

pub(super) unsafe extern "C" fn jal(cpu: &mut Cpu, mut pc: *const u8) -> (*const u8, *const u8) {
    let instr = unsafe { &*pc.cast::<crate::transpile::llr::Instruction>() };
    let vpc = pc.addr() - cpu.host_memory_start.addr();

    println!("  imm  : 0x{:08x}", instr.imm);
    println!("  pc   : 0x{:02x}", vpc);

    let addr = instr.imm.wrapping_add(vpc as u32);

    println!("  addr : 0x{:08x}", addr);

    let next_pc = unsafe { cpu.host_memory_start.add(addr as usize) };
    let next_fn = unsafe { DISPATCH.get_unchecked(*next_pc as usize) };
    (next_pc, next_fn as *const _ as *const _)
}

pub(super) unsafe extern "C" fn jalr(cpu: &mut Cpu, mut pc: *const u8) -> (*const u8, *const u8) {
    let instr = unsafe { &*pc.cast::<crate::transpile::llr::Instruction>() };

    println!("  imm  : 0x{:08x}", instr.imm);
    println!("  rs1  : 0x{:02x}", instr.rs1);
    // println!("  pc   : 0x{:02x}", cpu.pc);
    println!("  rs1_v: 0x{:08x}", cpu.regs[instr.rs1 as usize]);

    let addr = instr.imm + cpu.regs.get_unchecked(instr.rs1 as usize) & !1;

    println!("  addr : 0x{:08x}", addr);

    let next_pc = unsafe { cpu.host_memory_start.add(addr as usize) };
    let next_fn = unsafe { DISPATCH.get_unchecked(*next_pc as usize) };
    (next_pc, next_fn as *const _ as *const _)
}

pub(super) unsafe extern "C" fn lui(cpu: &mut Cpu, mut pc: *const u8) -> (*const u8, *const u8) {
    let instr = unsafe { &*pc.cast::<crate::transpile::llr::Instruction>() };

    println!("  imm  : 0x{:08x}", instr.imm);

    unsafe { cpu.reg_set(instr.rd, instr.imm << 12) };

    println!("  rd_v : 0x{:08x}", unsafe { cpu.reg(instr.rd) });

    unsafe { move_next(pc) }
}

pub(super) unsafe extern "C" fn sw(cpu: &mut Cpu, mut pc: *const u8) -> (*const u8, *const u8) {
    let instr = unsafe { &*pc.cast::<crate::transpile::llr::Instruction>() };

    println!("  imm  : 0x{:08x}", instr.imm);
    println!("  rs1  : 0x{:02x}", instr.rs1);
    println!("  rs2  : 0x{:02x}", instr.rs2);
    println!("  rs1_v: 0x{:08x}", cpu.regs[instr.rs1 as usize]);
    println!("  rs2_v: 0x{:08x}", cpu.regs[instr.rs2 as usize]);

    let addr = instr.imm.wrapping_add(*unsafe { cpu.reg(instr.rs1) }) as usize;

    println!("  addr : 0x{:08x}", addr);

    cpu.periphery.mem_w32(addr, *unsafe { cpu.reg(instr.rs2) });

    println!("  memw : 0x{:08x}", addr & !0b11);
    println!("  memwv: 0x{:08x}", cpu.periphery.mem_r32(addr & !0b11));

    unsafe { move_next(pc) }
}

