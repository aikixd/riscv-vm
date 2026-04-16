use std::io::Write;
use std::ptr;

use crate::transpile::riscv::instructions::Instruction as RiscvInstr;
use crate::transpile::riscv::instructions::InstructionName as RiscvInstrName;

#[repr(u8)]
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum InstructionName {
    Illegal = 0, // Important
    Lui,
    Auipc,
    Jal,
    Jalr,
    Addi,
    Slli,
    Srli,
    Srai,
    Slti,
    Sltiu,
    Xori,
    Ori,
    Andi,
    Mul,
    Mulh,
    Mulhsu,
    Mulhu,
    Div,
    Divu,
    Rem,
    Remu,
    Add,
    Sub,
    Sll,
    Rol,
    Srl,
    Sra,
    Ror,
    Slt,
    Sltu,
    Xor,
    Or,
    And,
    Beq,
    Bne,
    Blt,
    Bge,
    Bltu,
    Bgeu,
    Lhu,
    Lbu,
    Lw,
    Lh,
    Lb,
    Sb,
    Sh,
    Sw,
    ECall,
    Zimop,
    ZicsrDelegation,
    ZicsrMarkerCsr,
    ZicsrNonDeterminism,
}

#[repr(C, align(8))]
#[derive(Debug)]
pub(crate) struct Instruction {
    pub name: InstructionName,
    pub rs1: u8,
    pub rs2: u8,
    pub rd: u8,
    pub imm: u32,
}

impl Instruction {
    pub fn new(name: InstructionName, rs1: u8, rs2: u8, rd: u8, imm: u32) -> Self {
        Self { name, rs1, rs2, rd, imm }
    }

    pub fn emit(&self, dst: &mut impl Write) -> Result<usize, String> {
        dst.write_all(
            unsafe { 
                &*ptr::slice_from_raw_parts(
                    ptr::from_ref(self).cast(), 
                    core::mem::size_of::<Self>()
               ) 
            }
        )
            .map(|_| core::mem::size_of::<Self>())
            .map_err(|x| x.to_string())
    }
}

pub(crate) fn map(instr: &RiscvInstr) -> Instruction {
    match instr.name {
        RiscvInstrName::ILLEGAL => Instruction::new(InstructionName::Illegal, instr.rs1, instr.rs2, instr.rd, instr.imm),
        RiscvInstrName::LUI => Instruction::new(InstructionName::Lui, instr.rs1, instr.rs2, instr.rd, instr.imm),
        RiscvInstrName::AUIPC => Instruction::new(InstructionName::Auipc, instr.rs1, instr.rs2, instr.rd, instr.imm),
        RiscvInstrName::JAL => Instruction::new(InstructionName::Jal, instr.rs1, instr.rs2, instr.rd, instr.imm.wrapping_mul(2)),
        RiscvInstrName::JALR => Instruction::new(InstructionName::Jalr, instr.rs1, instr.rs2, instr.rd, instr.imm.wrapping_mul(2)),
        RiscvInstrName::ADDI => Instruction::new(InstructionName::Addi, instr.rs1, instr.rs2, instr.rd, instr.imm),
        RiscvInstrName::SLLI => Instruction::new(InstructionName::Slli, instr.rs1, instr.rs2, instr.rd, instr.imm),
        RiscvInstrName::SRLI => Instruction::new(InstructionName::Srli, instr.rs1, instr.rs2, instr.rd, instr.imm),
        RiscvInstrName::SRAI => Instruction::new(InstructionName::Srai, instr.rs1, instr.rs2, instr.rd, instr.imm),
        RiscvInstrName::SLTI => Instruction::new(InstructionName::Slti, instr.rs1, instr.rs2, instr.rd, instr.imm),
        RiscvInstrName::SLTIU => Instruction::new(InstructionName::Sltiu, instr.rs1, instr.rs2, instr.rd, instr.imm),
        RiscvInstrName::XORI => Instruction::new(InstructionName::Xori, instr.rs1, instr.rs2, instr.rd, instr.imm),
        RiscvInstrName::ORI => Instruction::new(InstructionName::Ori, instr.rs1, instr.rs2, instr.rd, instr.imm),
        RiscvInstrName::ANDI => Instruction::new(InstructionName::Andi, instr.rs1, instr.rs2, instr.rd, instr.imm),
        RiscvInstrName::MUL => Instruction::new(InstructionName::Mul, instr.rs1, instr.rs2, instr.rd, instr.imm),
        RiscvInstrName::MULH => Instruction::new(InstructionName::Mulh, instr.rs1, instr.rs2, instr.rd, instr.imm),
        RiscvInstrName::MULHSU => Instruction::new(InstructionName::Mulhsu, instr.rs1, instr.rs2, instr.rd, instr.imm),
        RiscvInstrName::MULHU => Instruction::new(InstructionName::Mulhu, instr.rs1, instr.rs2, instr.rd, instr.imm),
        RiscvInstrName::DIV => Instruction::new(InstructionName::Div, instr.rs1, instr.rs2, instr.rd, instr.imm),
        RiscvInstrName::DIVU => Instruction::new(InstructionName::Divu, instr.rs1, instr.rs2, instr.rd, instr.imm),
        RiscvInstrName::REM => Instruction::new(InstructionName::Rem, instr.rs1, instr.rs2, instr.rd, instr.imm),
        RiscvInstrName::REMU => Instruction::new(InstructionName::Remu, instr.rs1, instr.rs2, instr.rd, instr.imm),
        RiscvInstrName::ADD => Instruction::new(InstructionName::Add, instr.rs1, instr.rs2, instr.rd, instr.imm),
        RiscvInstrName::SUB => Instruction::new(InstructionName::Sub, instr.rs1, instr.rs2, instr.rd, instr.imm),
        RiscvInstrName::SLL => Instruction::new(InstructionName::Sll, instr.rs1, instr.rs2, instr.rd, instr.imm),
        RiscvInstrName::ROL => Instruction::new(InstructionName::Rol, instr.rs1, instr.rs2, instr.rd, instr.imm),
        RiscvInstrName::SRL => Instruction::new(InstructionName::Srl, instr.rs1, instr.rs2, instr.rd, instr.imm),
        RiscvInstrName::SRA => Instruction::new(InstructionName::Sra, instr.rs1, instr.rs2, instr.rd, instr.imm),
        RiscvInstrName::ROR => Instruction::new(InstructionName::Ror, instr.rs1, instr.rs2, instr.rd, instr.imm),
        RiscvInstrName::SLT => Instruction::new(InstructionName::Slt, instr.rs1, instr.rs2, instr.rd, instr.imm),
        RiscvInstrName::SLTU => Instruction::new(InstructionName::Sltu, instr.rs1, instr.rs2, instr.rd, instr.imm),
        RiscvInstrName::XOR => Instruction::new(InstructionName::Xor, instr.rs1, instr.rs2, instr.rd, instr.imm),
        RiscvInstrName::OR => Instruction::new(InstructionName::Or, instr.rs1, instr.rs2, instr.rd, instr.imm),
        RiscvInstrName::AND => Instruction::new(InstructionName::And, instr.rs1, instr.rs2, instr.rd, instr.imm),
        RiscvInstrName::BEQ => Instruction::new(InstructionName::Beq, instr.rs1, instr.rs2, instr.rd, instr.imm.wrapping_mul(2)),
        RiscvInstrName::BNE => Instruction::new(InstructionName::Bne, instr.rs1, instr.rs2, instr.rd, instr.imm.wrapping_mul(2)),
        RiscvInstrName::BLT => Instruction::new(InstructionName::Blt, instr.rs1, instr.rs2, instr.rd, instr.imm.wrapping_mul(2)),
        RiscvInstrName::BGE => Instruction::new(InstructionName::Bge, instr.rs1, instr.rs2, instr.rd, instr.imm.wrapping_mul(2)),
        RiscvInstrName::BLTU => Instruction::new(InstructionName::Bltu, instr.rs1, instr.rs2, instr.rd, instr.imm.wrapping_mul(2)),
        RiscvInstrName::BGEU => Instruction::new(InstructionName::Bgeu, instr.rs1, instr.rs2, instr.rd, instr.imm.wrapping_mul(2)),
        RiscvInstrName::LHU => Instruction::new(InstructionName::Lhu, instr.rs1, instr.rs2, instr.rd, instr.imm),
        RiscvInstrName::LBU => Instruction::new(InstructionName::Lbu, instr.rs1, instr.rs2, instr.rd, instr.imm),
        RiscvInstrName::LW => Instruction::new(InstructionName::Lw, instr.rs1, instr.rs2, instr.rd, instr.imm),
        RiscvInstrName::LH => Instruction::new(InstructionName::Lh, instr.rs1, instr.rs2, instr.rd, instr.imm),
        RiscvInstrName::LB => Instruction::new(InstructionName::Lb, instr.rs1, instr.rs2, instr.rd, instr.imm),
        RiscvInstrName::SB => Instruction::new(InstructionName::Sb, instr.rs1, instr.rs2, instr.rd, instr.imm),
        RiscvInstrName::SH => Instruction::new(InstructionName::Sh, instr.rs1, instr.rs2, instr.rd, instr.imm),
        RiscvInstrName::SW => Instruction::new(InstructionName::Sw, instr.rs1, instr.rs2, instr.rd, instr.imm),
        RiscvInstrName::ECALL => Instruction::new(InstructionName::ECall, instr.rs1, instr.rs2, instr.rd, instr.imm),
        RiscvInstrName::ZIMOP => Instruction::new(InstructionName::Zimop, instr.rs1, instr.rs2, instr.rd, instr.imm),
        RiscvInstrName::ZICSR_DELEGATION => Instruction::new(InstructionName::ZicsrDelegation, instr.rs1, instr.rs2, instr.rd, instr.imm),
        RiscvInstrName::ZICSR_MARKER_CSR => Instruction::new(InstructionName::ZicsrMarkerCsr, instr.rs1, instr.rs2, instr.rd, instr.imm),
        RiscvInstrName::ZICSR_NON_DETERMINISM => Instruction::new(InstructionName::ZicsrNonDeterminism, instr.rs1, instr.rs2, instr.rd, instr.imm),
    }
}
