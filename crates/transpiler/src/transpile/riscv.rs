use crate::transpile::riscv::{encoding_types::{BTypeOpcode, ITypeOpcode, JTypeOpcode, STypeOpcode, UTypeOpcode}, instructions::{Instruction, InstructionImmArgs, InstructionName, GROUP_IMM_ADD, GROUP_IMM_AND, GROUP_IMM_OR, GROUP_IMM_SLL, GROUP_IMM_SLT, GROUP_IMM_SLTU, GROUP_IMM_SRA, GROUP_IMM_SRL, GROUP_IMM_XOR, M_EXT_FUNCT7, OPCODE_AUIPC, OPCODE_BRANCH, OPCODE_JAL, OPCODE_JALR, OPCODE_LOAD, OPCODE_LUI, OPCODE_STORE, OPCODE_SYSTEM, OP_IMM_SUBMASK, OP_SUBMASK, ROT_FUNCT7, SLL_FUNCT7, SRA_FUNCT7, SRL_FUNCT7, SUB_FUNCT7}};
use decode::*;

mod encoding_types {
    use super::decode::*;
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub struct UTypeOpcode;

    impl UTypeOpcode {
        #[must_use]
        #[inline(always)]
        pub const fn imm(src: u32) -> u32 {
            get_bits_and_shift_right(src, 12, 20, 0)
        }
    }

    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub struct JTypeOpcode;

    impl JTypeOpcode {
        #[must_use]
        #[inline(always)]
        pub const fn imm(src: u32) -> u32 {
            get_bits_and_shift_right(src, 21, 10, 21 - 1)
                | get_bits_and_shift_right(src, 20, 1, 20 - 11)
                | get_bits_and_shift_right(src, 12, 8, 0)
                | get_bits_and_shift_right(src, 31, 1, 31 - 20)
        }
    }

    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub struct BTypeOpcode;

    impl BTypeOpcode {
        #[must_use]
        #[inline(always)]
        pub const fn rs1(src: u32) -> u32 {
            get_bits_and_align_right(src, 15, 5)
        }

        #[must_use]
        #[inline(always)]
        pub const fn rs2(src: u32) -> u32 {
            get_bits_and_align_right(src, 20, 5)
        }

        #[must_use]
        #[inline(always)]
        pub const fn funct3(src: u32) -> u32 {
            get_bits_and_align_right(src, 12, 3)
        }

        #[must_use]
        #[inline(always)]
        pub const fn imm(src: u32) -> u32 {
            get_bits_and_shift_right(src, 8, 4, 8 - 1)
            | get_bits_and_shift_right(src, 25, 6, 25 - 5)
            | get_bits_and_shift_left(src, 7, 1, 11 - 7)
            | get_bits_and_shift_right(src, 31, 1, 31 - 12)
        }
    }


    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub struct ITypeOpcode;

    impl ITypeOpcode {
        #[must_use]
        #[inline(always)]
        pub const fn rs1(src: u32) -> u32 {
            get_bits_and_align_right(src, 15, 5)
        }

        #[must_use]
        #[inline(always)]
        pub const fn funct3(src: u32) -> u32 {
            get_bits_and_align_right(src, 12, 3)
        }

        #[must_use]
        #[inline(always)]
        pub const fn imm(src: u32) -> u32 {
            get_bits_and_align_right(src, 20, 12)
        }
    }

    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub struct STypeOpcode;

    impl STypeOpcode {
        #[must_use]
        #[inline(always)]
        pub const fn rs1(src: u32) -> u32 {
            get_bits_and_align_right(src, 15, 5)
        }

        #[must_use]
        #[inline(always)]
        pub const fn rs2(src: u32) -> u32 {
            get_bits_and_align_right(src, 20, 5)
        }

        #[must_use]
        #[inline(always)]
        pub const fn funct3(src: u32) -> u32 {
            get_bits_and_align_right(src, 12, 3)
        }

        #[must_use]
        #[inline(always)]
        pub const fn imm(src: u32) -> u32 {
            get_bits_and_align_right(src, 7, 5) | get_bits_and_shift_right(src, 25, 7, 25 - 5)
        }
    }
}

pub mod decode {
    #[inline(always)]
    pub const fn set_bit(dst: &mut u32, bit: u32) {
        *dst |= 1u32 << bit;
    }

    #[inline(always)]
    pub const fn set_bits_to_value(dst: &mut u32, bit_offset: u32, value: u32) {
        *dst |= value << bit_offset;
    }

    #[inline(always)]
    pub const fn clear_bit(dst: &mut u32, bit: u32) {
        *dst &= !(1u32 << bit);
    }

    #[must_use]
    #[inline(always)]
    pub const fn test_bit(src: u32, bit: u32) -> bool {
        src & (1u32 << bit) != 0
    }

    #[must_use]
    #[inline(always)]
    pub const fn get_bit_right_aligned(src: u32, bit: u32) -> u32 {
        (src >> bit) & 1
    }

    #[must_use]
    #[inline(always)]
    pub const fn get_bit_unaligned(src: u32, bit: u32) -> u32 {
        src & (1u32 << bit)
    }

    #[inline(always)]
    pub const fn sign_extend(dst: &mut u32, total_bits: u32) {
        if *dst & (1 << (total_bits - 1)) != 0 {
            *dst |= !((1 << total_bits) - 1); // put 1s into higher bits
        }
    }

    #[must_use]
    #[inline(always)]
    pub const fn get_bits_and_align_right(src: u32, from_bit: u32, num_bits: u32) -> u32 {
        let mask = ((1 << num_bits) - 1) << from_bit;
        (src & mask) >> from_bit
    }

    #[inline(always)]
    pub const fn clear_bits(dst: &mut u32, from_bit: u32, num_bits: u32) {
        let mask = ((1 << num_bits) - 1) << from_bit;
        *dst &= !mask;
    }

    #[must_use]
    #[inline(always)]
    pub const fn get_bits_and_shift_right(src: u32, from_bit: u32, num_bits: u32, shift: u32) -> u32 {
        let mask = ((1 << num_bits) - 1) << from_bit;
        (src & mask) >> shift
    }

    #[must_use]
    #[inline(always)]
    pub const fn get_bits_and_shift_left(src: u32, from_bit: u32, num_bits: u32, shift: u32) -> u32 {
        let mask = ((1 << num_bits) - 1) << from_bit;
        (src & mask) << shift
    }

    #[must_use]
    #[inline(always)]
    pub const fn sign_extend_16(src: u32) -> u32 {
        let mut value = src & 0x0000ffff;
        sign_extend(&mut value, 16);

        value
    }

    #[must_use]
    #[inline(always)]
    pub const fn sign_extend_8(src: u32) -> u32 {
        let mut value = src & 0x000000ff;
        sign_extend(&mut value, 8);

        value
    }

    #[must_use]
    #[inline(always)]
    pub const fn zero_extend_16(src: u32) -> u32 {
        src & 0x0000ffff
    }

    #[must_use]
    #[inline(always)]
    pub const fn zero_extend_8(src: u32) -> u32 {
        src & 0x000000ff
    }

    #[must_use]
    #[inline(always)]
    pub const fn get_formal_rs1(src: u32) -> u32 {
        get_bits_and_align_right(src, 15, 5)
    }

    #[must_use]
    #[inline(always)]
    pub const fn get_formal_rs2(src: u32) -> u32 {
        get_bits_and_align_right(src, 20, 5)
    }

}

pub mod instructions {

    // pub const OPCODES_MAP: [Instruction; 256] = {
    //     let mut map = [OPCODE_UNDEFINED; 256];
    //     map[OPCODE_LUI as usize] = OPCODE_LUI_INST;
    //     map[OPCODE_AUIPC as usize] = OPCODE_AUIPC_INST;
    //     map[OPCODE_JAL as usize] = OPCODE_JAL_INST;
    //     map[OPCODE_JALR as usize] = OPCODE_JALR_INST;
    //     map[OPCODE_BRANCH as usize] = OPCODE_BRANCH_INST;
    //     map[OPCODE_LOAD as usize] = OPCODE_LOAD_INST;
    //     map[OPCODE_STORE as usize] = OPCODE_STORE_INST;
    //     map[OPCODE_SYSTEM as usize] = OPCODE_SYSTEM_INST;
    //     map[OPCODE_SUBMASK_IMM as usize] = OPCODE_GROUP_IMM_INST;
    //     map[OPCODE_SUBMASK as usize] = OPCODE_GROUP_INST;
    //     map
    // };

    pub const OP_IMM_SUBMASK: u8 = 0b0010011;
    pub const OP_SUBMASK: u8 = 0b0110011;


    pub const OPCODE_LUI: u8 = 0b0110111;
    pub const OPCODE_AUIPC: u8 = 0b0010111;
    pub const OPCODE_JAL: u8 = 0b1101111;
    pub const OPCODE_JALR: u8 = 0b1100111;
    pub const OPCODE_BRANCH: u8 = 0b1100011;
    pub const OPCODE_LOAD: u8 = 0b0000011;
    pub const OPCODE_STORE: u8 = 0b0100011;
    pub const OPCODE_SYSTEM: u8 = 0b1110011;

    pub const GROUP_IMM_ADD: u8 = 0b000;
    pub const GROUP_IMM_SLL: u8 = 0b001;
    pub const GROUP_IMM_SLT: u8 = 0b010;
    pub const GROUP_IMM_SLTU: u8 = 0b011;
    pub const GROUP_IMM_XOR: u8 = 0b100;
    pub const GROUP_IMM_SRL: u8 = 0b101;
    pub const GROUP_IMM_SRA: u8 = 0b101;
    pub const GROUP_IMM_ROR: u8 = 0b101;
    pub const GROUP_IMM_OR: u8 = 0b110;
    pub const GROUP_IMM_AND: u8 = 0b111;

    pub(crate) const SUB_FUNCT7: u8 = 0b0100000;
    pub(crate) const SLL_FUNCT7: u8 = 0;
    pub(crate) const SRL_FUNCT7: u8 = 0;
    pub(crate) const SRA_FUNCT7: u8 = 0b0100000;
    pub(crate) const ROT_FUNCT7: u8 = 0b0110000;
    pub(crate) const M_EXT_FUNCT7: u8 = 0b0000001;

    #[allow(non_camel_case_types)]
    #[derive(Debug, PartialEq, Eq)]
    pub enum InstructionName {
        ILLEGAL,
        LUI,
        AUIPC,
        JAL,
        JALR,
        ECALL,
        ADDI,
        SLLI,
        SRLI,
        SRAI,
        SLTI,
        SLTIU,
        XORI,
        ORI,
        ANDI,
        MUL,
        MULH,
        MULHSU,
        MULHU,
        DIV,
        DIVU,
        REM,
        REMU,
        ADD,
        SUB,
        SLL,
        ROL,
        SRL,
        SRA,
        ROR,
        SLT,
        SLTU,
        XOR,
        OR,
        AND,
        BEQ,
        BNE,
        BLT,
        BGE,
        BLTU,
        BGEU,
        LHU,
        LBU,
        LW,
        LH,
        LB,
        SB,
        SH,
        SW,
        ZIMOP,
        ZICSR_DELEGATION,
        ZICSR_MARKER_CSR,
        ZICSR_NON_DETERMINISM,
    }

    #[derive(Debug)]
    pub struct Instruction {
        pub name: InstructionName,
        pub rs1: u8,
        pub rs2: u8,
        pub rd: u8,
        pub imm: u32,
    }

    pub enum InstructionImmArgs {
        U32(u32),
        U8U8U16 { a: u8, b: u8, c: u16 }
    }

    impl Instruction {
        pub fn from_imm(name: InstructionName, rs1: u8, rs2: u8, rd: u8, imm: u32) -> Self {
            let r = Self { name, rs1, rs2, rd, imm };
            println!("parsed riscv {:?}", r);
            r
        }
    }

}



#[must_use]
#[inline(always)]
pub const fn funct3_bits(src: u32) -> u8 {
    ((src >> 12) & 0b111) as u8
}

#[must_use]
#[inline(always)]
pub const fn funct7_bits(src: u32) -> u8 {
    ((src >> 25) & 0b1111111) as u8
}

#[must_use]
#[inline(always)]
pub const fn get_opcode_bits(src: u32) -> u8 {
    (src & 0b01111111) as u8 // opcode is always lowest 7 bits
}

#[must_use]
#[inline(always)]
pub const fn get_rd_bits(src: u32) -> u8 {
    ((src >> 7) & 0b00011111) as u8
}

#[must_use]
#[inline(always)]
pub const fn get_formal_rs1_bits(src: u32) -> u8 {
    ((src >> 15) & 0b00011111) as u8
}

#[must_use]
#[inline(always)]
pub const fn get_formal_rs2_bits(src: u32) -> u8 {
    ((src >> 20) & 0b00011111) as u8
}


pub fn decode(opcode: u32) -> Instruction {

    let rd = get_rd_bits(opcode);
    let formal_rs1 = get_formal_rs1_bits(opcode);
    let formal_rs2 = get_formal_rs2_bits(opcode);
    let op = get_opcode_bits(opcode);
    let funct3 = funct3_bits(opcode);
    let funct7 = funct7_bits(opcode);

    let instruction = match op {
        OPCODE_LUI => {
            // U format
            let imm = UTypeOpcode::imm(opcode);

            Instruction::from_imm(InstructionName::LUI, formal_rs1, formal_rs2, rd, imm)
        }
        OPCODE_AUIPC => {
            // U format
            let imm = UTypeOpcode::imm(opcode);
            println!("auipc decode 0x{:08x}, {}", imm, imm as i32);

            Instruction::from_imm(InstructionName::AUIPC, formal_rs1, formal_rs2, rd, imm)
        }
        OPCODE_JAL => {
            // J format
            let mut imm: u32 = JTypeOpcode::imm(opcode);
            sign_extend(&mut imm, 21);

            Instruction::from_imm(InstructionName::JAL, formal_rs1, formal_rs2, rd, imm)
        }
        OPCODE_JALR => {
            // I format
            let mut imm: u32 = ITypeOpcode::imm(opcode);
            // println!("raw 0x{:08x}, {}", imm, imm as i32);
            // quasi sign extend
            sign_extend(&mut imm, 12);
            // println!("0x{:08x}, {}", imm, imm as i32);
            Instruction::from_imm(InstructionName::JALR, formal_rs1, formal_rs2, rd, imm)
        }
        OPCODE_BRANCH => {
            // B format
            let mut imm = BTypeOpcode::imm(opcode);
            sign_extend(&mut imm, 13);

            let isntr = match funct3 {
                0 => Instruction::from_imm(InstructionName::BEQ, formal_rs1, formal_rs2, rd, imm),
                1 => Instruction::from_imm(InstructionName::BNE, formal_rs1, formal_rs2, rd, imm),
                4 => Instruction::from_imm(InstructionName::BLT, formal_rs1, formal_rs2, rd, imm),
                5 => Instruction::from_imm(InstructionName::BGE, formal_rs1, formal_rs2, rd, imm),
                6 => Instruction::from_imm(InstructionName::BLTU, formal_rs1, formal_rs2, rd, imm),
                7 => Instruction::from_imm(InstructionName::BGEU, formal_rs1, formal_rs2, rd, imm),
                _ => {
                    panic!("Unknown opcode 0x{:08x}", opcode);
                }
            };

            isntr
        }
        OP_IMM_SUBMASK => {
            let mut imm = ITypeOpcode::imm(opcode);
            sign_extend(&mut imm, 12);

            let instr = match funct3 {
                GROUP_IMM_ADD => {
                    Instruction::from_imm(InstructionName::ADDI, formal_rs1, formal_rs2, rd, imm)
                }
                GROUP_IMM_SLL if funct7 == SLL_FUNCT7 => {
                    // Shift is encoded in the lowest 5 bits
                    Instruction::from_imm(InstructionName::SLLI, formal_rs1, formal_rs2, rd, imm & 0x1f)
                }
                GROUP_IMM_SRL if funct7 == SRL_FUNCT7 => {
                    // Shift is encoded in the lowest 5 bits
                    Instruction::from_imm(InstructionName::SRLI, formal_rs1, formal_rs2, rd, imm & 0x1f)
                }
                GROUP_IMM_SRA if funct7 == SRA_FUNCT7 => {
                    // Shift is encoded in the lowest 5 bits
                    Instruction::from_imm(InstructionName::SRAI, formal_rs1, formal_rs2, rd, imm & 0x1f)
                }
                0b101 if funct7 == ROT_FUNCT7 => {
                    panic!("not supporting rotate family")
                    // Arithmetic shift right
                    // shift is encoded in lowest 5 bits

                    // if Config::SUPPORT_ROT {
                    //     operand_1.rotate_right(operand_2 & 0x1f)
                    // } else {
                    //     panic!("Unknown opcode 0x{:08x}", opcode);
                    // }
                }
                GROUP_IMM_SLT => {
                    Instruction::from_imm(InstructionName::SLTI, formal_rs1, formal_rs2, rd, imm)
                }
                GROUP_IMM_SLTU => {
                    Instruction::from_imm(InstructionName::SLTIU, formal_rs1, formal_rs2, rd, imm)
                }
                GROUP_IMM_XOR => {
                    Instruction::from_imm(InstructionName::XORI, formal_rs1, formal_rs2, rd, imm)
                }
                GROUP_IMM_OR => {
                    Instruction::from_imm(InstructionName::ORI, formal_rs1, formal_rs2, rd, imm)
                }
                GROUP_IMM_AND => {
                    Instruction::from_imm(InstructionName::ANDI, formal_rs1, formal_rs2, rd, imm)
                }
                _ => {
                    panic!("Unknown opcode 0x{:08x}", opcode);
                }
            };

            instr
        }
        OP_SUBMASK => {
            if funct7 == M_EXT_FUNCT7 {
                // Multiplication extension
                match funct3 {
                    0b000 => {
                        Instruction::from_imm(InstructionName::MUL, formal_rs1, formal_rs2, rd, 0)
                    }
                    0b001 => {
                        Instruction::from_imm(InstructionName::MULH, formal_rs1, formal_rs2, rd, 0)
                    }
                    0b010 => {
                        Instruction::from_imm(InstructionName::MULHSU, formal_rs1, formal_rs2, rd, 0)
                    }
                    0b011 => {
                        Instruction::from_imm(InstructionName::MULHU, formal_rs1, formal_rs2, rd, 0)
                    }
                    0b100 => {
                        Instruction::from_imm(InstructionName::DIV, formal_rs1, formal_rs2, rd, 0)
                    }
                    0b101 => {
                        Instruction::from_imm(InstructionName::DIVU, formal_rs1, formal_rs2, rd, 0)
                    }
                    0b110 => {
                        Instruction::from_imm(InstructionName::REM, formal_rs1, formal_rs2, rd, 0)
                    }
                    0b111 => {
                        Instruction::from_imm(InstructionName::REMU, formal_rs1, formal_rs2, rd, 0)
                    }

                    _ => unreachable!()
                }
                
            } else {
                // basic set
                match funct3 {
                    0b000 if funct7 == 0 => {
                        Instruction::from_imm(InstructionName::ADD, formal_rs1, formal_rs2, rd, 0)
                    }
                    0b000 if funct7 == SUB_FUNCT7 => {
                        Instruction::from_imm(InstructionName::SUB, formal_rs1, formal_rs2, rd, 0)
                    }
                    0b001 if funct7 == SLL_FUNCT7 => {
                        Instruction::from_imm(InstructionName::SLL, formal_rs1, formal_rs2, rd, 0)
                    }
                    0b001 if funct7 == ROT_FUNCT7 => {
                        Instruction::from_imm(InstructionName::ROL, formal_rs1, formal_rs2, rd, 0)
                    }
                    0b101 if funct7 == SRL_FUNCT7 => {
                        Instruction::from_imm(InstructionName::SRL, formal_rs1, formal_rs2, rd, 0)
                    }
                    0b101 if funct7 == SRA_FUNCT7 => {
                        Instruction::from_imm(InstructionName::SRA, formal_rs1, formal_rs2, rd, 0)
                    }
                    0b101 if funct7 == ROT_FUNCT7 => {
                        Instruction::from_imm(InstructionName::ROR, formal_rs1, formal_rs2, rd, 0)
                    }
                    0b010 => {
                        Instruction::from_imm(InstructionName::SLT, formal_rs1, formal_rs2, rd, 0)
                    }
                    0b011 => {
                        Instruction::from_imm(InstructionName::SLTU, formal_rs1, formal_rs2, rd, 0)
                    }
                    0b100 => {
                        Instruction::from_imm(InstructionName::XOR, formal_rs1, formal_rs2, rd, 0)
                    }
                    0b110 => {
                        Instruction::from_imm(InstructionName::OR, formal_rs1, formal_rs2, rd, 0)
                    }
                    0b111 => {
                        Instruction::from_imm(InstructionName::AND, formal_rs1, formal_rs2, rd, 0)
                    }
                    _ => {
                        panic!("Unknown opcode 0x{:08x}", opcode);
                    }
                }
            }
        }
        OPCODE_LOAD => {
            let mut imm = ITypeOpcode::imm(opcode);
            sign_extend(&mut imm, 12);

            match funct3 {
                a @ 0 | a @ 1 | a @ 2 | a @ 4 | a @ 5 => {
                    let instr = match a {
                        0 => {
                            Instruction::from_imm(InstructionName::LB, formal_rs1, formal_rs2, rd, imm)
                        }
                        1 => {
                            Instruction::from_imm(InstructionName::LH, formal_rs1, formal_rs2, rd, imm)
                        }
                        2 => {
                            Instruction::from_imm(InstructionName::LW, formal_rs1, formal_rs2, rd, imm)
                        }
                        4 => {
                            Instruction::from_imm(InstructionName::LBU, formal_rs1, formal_rs2, rd, imm)
                        }
                        5 => {
                            Instruction::from_imm(InstructionName::LHU, formal_rs1, formal_rs2, rd, imm)
                        }
                        _ => unreachable!(),
                    };

                    instr
                }
                _ => {
                    panic!("Unknown opcode 0x{:08x}", opcode);
                }
            }
        }
        OPCODE_STORE => {
            // STORE
            let mut imm = STypeOpcode::imm(opcode);
            sign_extend(&mut imm, 12);

            // access memory
            match funct3 {
                a @ 0 | a @ 1 | a @ 2 => {
                    let store_length = 1 << a;

                        match store_length {
                            1 => {
                                Instruction::from_imm(InstructionName::SB, formal_rs1, formal_rs2, rd, imm)
                            }
                            2 => {
                                Instruction::from_imm(InstructionName::SH, formal_rs1, formal_rs2, rd, imm)
                            }
                            4 => {
                                Instruction::from_imm(InstructionName::SW, formal_rs1, formal_rs2, rd, imm)
                            }
                            _ => unsafe { core::hint::unreachable_unchecked() },
                        }
                }
                _ => {
                    panic!("Unknown opcode 0x{:08x}", opcode);
                }
            }
        }
        OPCODE_SYSTEM => {
            // System/privileged ops (I-type).
            match funct3 {
                0b000 => {
                    let imm12 = ITypeOpcode::imm(opcode);
                    match imm12 {
                        0x000 => {
                            // ECALL: rd=0, rs1=0, imm12=0
                            if rd != 0 || formal_rs1 != 0 {
                                panic!("Illegal ECALL encoding: rd={}, rs1={}", rd, formal_rs1);
                            }
                            Instruction::from_imm(InstructionName::ECALL, 0, 0, 0, 0)
                        }
                        0x001 => {
                            // EBREAK: rd=0, rs1=0, imm12=1
                            if rd != 0 || formal_rs1 != 0 {
                                panic!("Illegal EBREAK encoding: rd={}, rs1={}", rd, formal_rs1);
                            }
                            Instruction::from_imm(InstructionName::ILLEGAL, 0, 0, 0, 0)
                        }
                        _ => {
                            panic!("Unimplemented SYSTEM imm12=0x{:03x}", imm12);
                        }
                    }
                }
                0b001 => {
                    let imm12 = ITypeOpcode::imm(opcode);
                    // CSRRW into c00 is illegal and is emitted as a guard.
                    if imm12 == 0xc00 {
                        // CSR read/write to c0 is illegal
                        Instruction::from_imm(InstructionName::ILLEGAL, 0, 0, 0, 0)
                    } else {
                        // CSR read/write aren't supported yet.
                        panic!("Unimplemented SYSTEM funct3=0b001, imm12=0x{:03x}", imm12);
                    }
                }
                _ => {
                    panic!("Unknown SYSTEM funct3=0b{:03b}", funct3);
                }
            }
        }
        _ => {
            panic!("Unknown opcode 0x{:08x}", opcode);
        }
    };

    instruction
}

