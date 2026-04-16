use std::time::Instant;
use std::{fmt::Debug};
use std::ptr;

use crate::{transpile::llr::{self, InstructionName}, vm::handlers_untraced::{illegal}};


type InstructionHandler = unsafe extern "C" fn(&mut Cpu, *const u8) -> (*const u8, *const u8);

static DISPATCH: [InstructionHandler; 256] = {
    let mut x = [illegal as InstructionHandler; 256];

    x[llr::InstructionName::Auipc as usize] = handlers_untraced::auipc;
    x[llr::InstructionName::Bne as usize] = handlers_untraced::bne;
    x[llr::InstructionName::Beq as usize] = handlers_untraced::beq;
    x[llr::InstructionName::Bltu as usize] = handlers_untraced::bltu;
    x[llr::InstructionName::Bgeu as usize] = handlers_untraced::bgeu;
    x[llr::InstructionName::Jal as usize] = handlers_untraced::jal;
    x[llr::InstructionName::Jalr as usize] = handlers_untraced::jalr;
    x[llr::InstructionName::Lui as usize] = handlers_untraced::lui;
    x[llr::InstructionName::Addi as usize] = handlers_untraced::addi;
    x[llr::InstructionName::Andi as usize] = handlers_untraced::andi;
    x[llr::InstructionName::Srli as usize] = handlers_untraced::srli;
    x[llr::InstructionName::Slli as usize] = handlers_untraced::slli;
    x[llr::InstructionName::Add as usize] = handlers_untraced::add;
    x[llr::InstructionName::Sub as usize] = handlers_untraced::sub;
    x[llr::InstructionName::Mul as usize] = handlers_untraced::mul;
    x[llr::InstructionName::Mulhu as usize] = handlers_untraced::mulhu;
    x[llr::InstructionName::Sw as usize] = handlers_untraced::sw;
    x[llr::InstructionName::Sb as usize] = handlers_untraced::sb;
    x[llr::InstructionName::Lw as usize] = handlers_untraced::lw;
    x[llr::InstructionName::Lbu as usize] = handlers_untraced::lbu;
    x[llr::InstructionName::ECall as usize] = handlers_untraced::ecall;
    x[llr::InstructionName::ZicsrNonDeterminism as usize] = handlers_untraced::non_determinism;
    x[llr::InstructionName::ZicsrDelegation as usize] = handlers_untraced::delegation;


    x
};

const ND_VALS: [u32; 2] = [ 0x00003f0f, 0x00003f0f ];

#[derive(Default, Debug)]
struct Oracle {
    nd_reads: usize
}

impl Oracle {
    pub fn read(&mut self) -> u32 {
        let r = ND_VALS[self.nd_reads];
        self.nd_reads += 1;
        r
    }
}

#[derive(Debug)]
pub(crate) struct Periphery {
    memory: Box<[u8]>,
    oracle: Oracle,
}

impl Periphery {
    pub fn mem_r8(&self, addr: usize) -> &u8 {
        debug_assert!(addr % 1 == 0);

        unsafe { &*ptr::from_ref(&self.memory[addr as usize]).cast::<u8>() }
    }

    pub fn mem_r16(&self, addr: usize) -> &u16 {
        debug_assert!(addr % 2 == 0);

        unsafe { &*ptr::from_ref(&self.memory[addr as usize]).cast::<u16>() }
    }

    pub fn mem_r32(&self, addr: usize) -> &u32 {
        debug_assert!(addr % 4 == 0);

        unsafe { &*ptr::from_ref(&self.memory[addr as usize]).cast::<u32>() }
    }

    pub fn mem_w8(&mut self, addr: usize, v: u8) {
        debug_assert!(addr % 1 == 0);

        unsafe {
            ptr::from_mut(&mut self.memory[addr as usize])
            .cast::<u8>()
            .write(v as u8) 
        };
    }

    pub fn mem_w16(&mut self, addr: usize, v: u16) {
        debug_assert!(addr % 2 == 0);

        unsafe {
            ptr::from_mut(&mut self.memory[addr as usize])
            .cast::<u16>()
            .write(v as u16) 
        };
    }

    pub fn mem_w32(&mut self, addr: usize, v: u32) {
        debug_assert!(addr % 4 == 0);

        unsafe {
            ptr::from_mut(&mut self.memory[addr as usize])
            .cast::<u32>()
            .write(v as u32) 
        };
    }
}

impl Default for Periphery {
    fn default() -> Self {
        use std::alloc;
        use std::slice::from_raw_parts_mut;

        let size = u32::MAX as usize;

        let layout = alloc::Layout::from_size_align(size, 64).expect("No moving parts.");
        let ptr = unsafe { alloc::alloc_zeroed(layout) } as *mut u8;
        assert!(ptr.is_null() == false);

        Self { 
            memory: unsafe { Box::from_raw(from_raw_parts_mut(ptr, size)) }  ,
            oracle: Oracle::default()
        }
    }
}

#[derive(Debug)]
pub(crate) struct Cpu {
    regs: [u32; 32],
    pc: u32,
    host_memory_start: *const u8,
    periphery: Periphery,
}

impl Default for Cpu {
    fn default() -> Self {
        let mut r = Self { 
            regs: Default::default(),
            pc: Default::default(),
            host_memory_start: Default::default(),
            periphery: Default::default() 
        };

        // Initialize the stack pointer to the top of memory, aligned to 16 bytes.
        *r.sp_mut() = r.periphery.memory.len() as u32 - 4 & !0xF;

        r
    }
}

impl Cpu {
    #[inline(always)]
    pub unsafe fn reg(&self, r: u8) -> &u32 {
        unsafe { self.regs.get_unchecked(r as usize) }
    }

    #[inline(always)]
    pub unsafe fn reg_set(&mut self, r: u8, val: u32) {
        if r == 0 { return } // x0 writes are ignored.
        unsafe { *self.regs.get_unchecked_mut(r as usize) = val };
    }

    #[inline(always)]
    pub fn sp_mut(&mut self) -> &mut u32 {
        &mut self.regs[2]
    }
}

pub fn run(bin: &[u8]) {

    let mut cpu = Cpu::default();


    let mut pc = ptr::from_ref(&bin[0]);
    let mut prev = pc;
    let fnix = unsafe { *pc.cast::<u8>() } as usize;
    let mut next_fn = unsafe { DISPATCH.get_unchecked(fnix) };

    assert!(pc.addr() % 8 == 0, "unaligned");

    cpu.host_memory_start = pc;

    let mut c = 0;

    let now = Instant::now();

    loop {
        let pcnamed = unsafe { &*pc.cast::<InstructionName>() };
        // println!("Count: {:?}, pc: 0x{:08x}, *pc: 0x{:08x}", c, pc.addr() - cpu.host_memory_start.addr(), pc.addr());
        // println!("Instruction: {:?}", pcnamed);
        let (npc, nnext_fn) = unsafe { next_fn(&mut cpu, pc) };
        pc = npc;
        next_fn = unsafe { &*nnext_fn.cast() };
        // if pc == prev { 
        //     println!("Done");
        //     break; 
        // }
        prev = pc;
        c += 1;

        if c > 1000000 {
            break;
        }
    }

    println!("c {}", c);
    println!("time {:?}", now.elapsed());
}

#[inline(always)]
unsafe fn move_next(mut pc: *const u8) -> (*const u8, *const u8) {
    // let next_pc = unsafe { pc.add(8) };

    get_dispatch(pc.add(8))

    // let next_fn = unsafe { DISPATCH.get_unchecked(*next_pc as usize) };
    //
    // (next_pc, next_fn as *const _ as *const _)
}

unsafe fn get_dispatch(mut next_pc: *const u8) -> (*const u8, *const u8) {
    let next_fn = unsafe { DISPATCH.get_unchecked(*next_pc as usize) };

    (next_pc, next_fn as *const _ as *const _)
}


mod handlers_untraced;

