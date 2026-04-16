pub(crate) mod riscv;
pub(crate) mod llr;

use std::{fmt::Debug, io::Write, ptr};

use elf::abi::{SHF_ALLOC, SHT_NOBITS};

use crate::{load::{RLink, RType, RiscvLoader, SectionId, Symbol, SymbolLocation}, transpile::riscv::instructions::Instruction};

pub fn risc<I: Iterator<Item = u32>>(iter: I) -> () {
    for (i, v) in iter.enumerate() {
        println!("decode isn {i}");
        riscv::decode(v);
    }
}

pub struct SectionHeader<'a> {
    kind: Option<SectionId>,
    f_nobits: bool,
    f_alloc: bool,
    name: &'a str,
    data_off: u64,
    data_va: u64,
    data_size: u64,
    data_align: u64,

}

impl<'a> Debug for SectionHeader<'a> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SectionHeader")
            .field("kind", &self.kind)
            .field("name", &self.name)
            .field("f_nobits", &self.f_nobits)
            .field("f_alloc", &self.f_alloc)
            .field("data_off", &format!("0x{:08x}", self.data_off))
            .field("data_va", &format!("0x{:08x}", self.data_va))
            .field("data_size", &format!("0x{:08x}", self.data_size))
            .finish()
    }
}

pub struct OpaqueSection<'a> {
    head: SectionHeader<'a>,
    data: &'a [u8],
}

impl<'a> Debug for OpaqueSection<'a> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("OpaqueSection")
            .field("head", &self.head)
            .field("data", &format!("[u8; 0x{:08x}]", self.data.len()))
            .finish()
    }
}


pub struct TranspileBase<'a> {
    loader: &'a RiscvLoader,
    instructions: Vec<Symbol<Instruction>>,
    relocations: Vec<Relocation>,
    pub(crate) sections: Vec<OpaqueSection<'a>>,
}

impl<'a> TranspileBase<'a> {
    pub fn new(loader: &'a RiscvLoader) -> Result<Self, String> {
        let instr = 
            loader
            .instructions(riscv::decode)
            .map_err(|x| x.to_string())?
            .map(|(instr, loc)| Symbol::new(instr, loc))
            .collect();

        let relocations = match loader.relocations()? {
            Some((r_link, relocations)) => {
                let relocations: Result<Vec<_>, _> = relocations.map(|x| Relocation::decode(loader, x, r_link)).collect();
                relocations
            },
            None => Ok(Vec::new())
        };

        // let (r_link, relocations) = loader.relocations()?;
        // let relocations: Result<Vec<_>, _> = relocations.map(|x| Relocation::decode(loader, x, r_link)).collect();

        let opaque_sections = loader
            .sections()?
            .map(|x| (x, SectionId::from_s_name(x.0).ok()))
            .map(|(x, k)| OpaqueSection {
                head: SectionHeader {
                    kind: k,
                    f_nobits: x.1.sh_type == SHT_NOBITS,
                    f_alloc: x.1.sh_flags as u32 & SHF_ALLOC == SHF_ALLOC,
                    name: x.0,
                    data_off: x.1.sh_offset,
                    data_va: x.1.sh_addr,
                    data_size: x.1.sh_size,
                    data_align: x.1.sh_addralign,
                },
                data: x.2,
            })
            .collect();

        let mut r = Self {
            loader,
            instructions: instr,
            relocations: relocations?,
            sections: opaque_sections,
        };


        r.sections.sort_by_key(|x| x.head.f_nobits);
        r.sections.sort_by_key(|x| !x.head.f_alloc);

        Ok(r)
    }

    pub fn emit(&self, dst: &mut impl Write) -> Result<TranspileMap, String> {
        let mut cursor = 0;

        let mut landed_sections = Vec::new();

        for sect in &self.sections {
            match sect.head.kind {
                Some(x) if x == SectionId::Absolute => {
                    unreachable!("Not a real section.");
                },
                Some(x) if x == SectionId::Text => {

                    println!("Emitting {} at 0x{:08x}, va 0x{:08x}, sized 0x{:08x}", sect.head.name, cursor, sect.head.data_va, sect.data.len() * 2);

                    let expected_cursor = cursor + sect.data.len() * 2;
                    let s_off = cursor;

                    assert!(s_off as u64 % sect.head.data_align == 0, "Wrong section alignment.");

                    for (i, instr) in self.instructions.iter().enumerate() {
                        let llri = llr::map(&instr.symbol_data);

                        let off = llri.emit(dst)?;

                        cursor += off;

                        assert_eq!(8, off, 
                            "We assume the llr instruction to be twice the size of riscv. \
                             If this ever changes, we'll need to implement a different map \
                             strategy.")
                    }

                    landed_sections.push((sect, SectionHeader {
                        kind: Some(x),
                        name: sect.head.name,
                        f_nobits: sect.head.f_nobits,
                        f_alloc: sect.head.f_alloc,
                        data_off: s_off as u64,
                        data_va: sect.head.data_va,
                        data_size: sect.head.data_size,
                        data_align: sect.head.data_align,
                    }));

                    assert_eq!(expected_cursor, cursor);
                },
                x if sect.head.f_alloc == true => {

                    let (s_off, s_va) = if sect.head.f_nobits == false {
                        let align_off = cursor.next_multiple_of(sect.head.data_align as usize) - cursor;

                        for _ in 0 .. align_off { dst.write_all(&[0]).map_err(|x| x.to_string())?; }

                        let s_off = cursor + align_off;



                        dst.write_all(sect.data).map_err(|x| x.to_string())?;

                        // Emitted sections start at the same va as their offset.
                        let s_va = s_off as u64;

                        assert!(s_off as u64 % sect.head.data_align == 0, "Wrong section alignment.");
                        println!("Emitting {} at 0x{:08x}, va 0x{:08x}, sized 0x{:08x}", sect.head.name, s_off, s_va, sect.data.len());
                        (s_off, s_va)
                    } else {
                        println!("Allocating {} at va 0x{:08x}, sized 0x{:08x}", sect.head.name, sect.head.data_va, sect.head.data_size);
                        assert!(sect.head.data_size == 0 || sect.head.data_va >= cursor as u64, "Attempt to allocate section into emitted code.");
                        (0, sect.head.data_va)
                    };

                    landed_sections.push((sect, SectionHeader {
                        kind: x,
                        name: sect.head.name,
                        f_nobits: sect.head.f_nobits,
                        f_alloc: sect.head.f_alloc,
                        data_off: s_off as u64,
                        data_va: s_va,
                        data_size: sect.head.data_size,
                        data_align: sect.head.data_align,
                    }));

                    cursor += sect.data.len();
                },
                _ => {
                    println!("Stripped section {}", sect.head.name)
                },
            }
        }

        Ok(TranspileMap { 
            map: landed_sections
                .into_iter()
                .map(|(from, to)| SectionMap { from, to })
                .collect() })
    }

    pub fn apply_relocations(&self, transpilation_map: &TranspileMap, bytes: &mut [u8]) -> Result<(), String> {
        let text_off = 
            transpilation_map
            .map
            .iter()
            .find(|x| x.to.kind == Some(SectionId::Text))
            .expect("We've found this section already.")
            .to.data_va;

        for r in &self.relocations {
            if r.semantics == RelocationSemantics::Relax { continue; }

            println!("");
            println!("Applying relocation {:x?}", r);

            println!("off:   0x{:08x}", r.offset);
            println!("off*2: 0x{:08x}", r.offset * 2);


            let map = transpilation_map.map
                .iter()
                .find(|x| x.from.head.kind == Some(r.target.section))
                .expect(&format!("couldnt find section {:?}", r.target.section));

            let stride_ratio = if r.target.section == SectionId::Text {2} else {1};

            println!("stride {}", stride_ratio);

            println!("to data va {:08x}", map.to.data_va);
            println!("rel off {:08x}", r.target.offset_rel);
            println!("tgt s size {:08x}", map.to.data_size);


            let s_addr = map.to.data_va + r.target.offset_rel * stride_ratio;

            // All relocations come from .rela.text
            let p_addr = text_off + r.offset as u64 * 2;

            println!("s_addr {:08x}", s_addr);

            let p = unsafe { &mut * ptr::from_mut(&mut bytes[r.offset as usize * 2]).cast::<llr::Instruction>() };

            
            println!("to {:#x?}", p);

            assert!(r.addedned == 0);

            let imm = match r.semantics {
                RelocationSemantics::Relax => {
                    // We don't do relaxations
                    p.imm
                },
                RelocationSemantics::Jal => {
                    println!("JAL {}", s_addr as i64 - p_addr as i64);
                    let v = s_addr as i64 - p_addr as i64;
                    println!("Jal full {}, 0x{:08x}", v, v);
                    // let v = (v + 0x800) >> 12;

                    println!("Jal {}, 0x{:08x}", v, v);

                    v as u32
                },
                RelocationSemantics::Branch => {

                    println!("Branch {}", s_addr as i64 - p_addr as i64);
                    let v = s_addr as i64 - p_addr as i64;
                    println!("Branch full {}, 0x{:08x}", v, v);
                    // let v = (v + 0x800) >> 12;

                    println!("Branch {}, 0x{:08x}", v, v);

                    v as u32
                },
                RelocationSemantics::PcRelHi20 => {
                    let v = s_addr as i64 - p_addr as i64;
                    println!("PcRelHi20 full {}, 0x{:08x}", v, v);
                    let v = (v + 0x800) >> 12;

                    println!("PcRelHi20 {}, 0x{:08x}", v, v);

                    v.try_into().unwrap()
                },
                RelocationSemantics::PcRelLo12I => {
                    assert!(r.target.section == SectionId::Text);
                    let rel_hi = self.relocations.iter().find(|x| x.semantics == RelocationSemantics::PcRelHi20 && x.offset as u64 == r.target.offset_rel).unwrap();
                    let map = transpilation_map.map
                        .iter()
                        .find(|x| x.from.head.kind == Some(rel_hi.target.section))
                        .expect("PcRelLo12I must have a related PcRelHi20");

                    let stride_ratio = if rel_hi.target.section == SectionId::Text {2} else {1};

                    let s_addr = map.to.data_va + rel_hi.target.offset_rel * stride_ratio;

                    println!("PcRelLo12I saddr {}, 0x{:08x}", s_addr, s_addr);
                    println!("PcRelLo12I stride {}", stride_ratio);

                    let p_addr = rel_hi.offset * 2;

                    let v = s_addr as i64 - p_addr as i64;
                    println!("PcRelLo12I full {}, 0x{:08x}", v, v);
                    let hi = (v + 0x800) >> 12;
                    let v = v - (hi << 12);

                    println!("PcRelLo12I {}, 0x{:08x}", v, v);

                    v as u32
                },
                RelocationSemantics::Hi20 => {
                    // VM doesn't do bit manipulation.
                    let v = ((s_addr + 0x800) >> 12) as i32;

                    println!("Hi20 {}, 0x{:08x}", v, v);

                    v as u32
                },
                RelocationSemantics::Lo12I => {
                    let hi = ((s_addr + 0x800) >> 12) as i32;
                    // VM doesn't do bit manipulation.
                    let v = (s_addr as i64 - ((hi as i64) << 12)) as i32;

                    println!("Hi20 {}, 0x{:08x}", v, v);

                    v as u32
                },
                RelocationSemantics::CallPlt => {
                    assert!(r.target.section == SectionId::Text);

                    // let instr = &self.instructions[r.offset as usize / 4];

                    assert!(p.name == llr::InstructionName::Auipc);

                    let p_next = unsafe { &mut * ptr::from_mut(&mut bytes[(r.offset + 4) as usize * 2]).cast::<llr::Instruction>() };
                    let tgt_instr = unsafe { &mut * ptr::from_mut(&mut bytes[(r.target.offset_rel) as usize * 2]).cast::<llr::Instruction>() };

                    println!("CallPlt next {:?}", p_next);
                    println!("CallPlt tgt {:?}", r.target);
                    println!("CallPlt tgt i {:?}", tgt_instr);

                    println!("next i imm {}", p_next.imm as i32);

                    let v = s_addr as i64 - p_addr as i64;
                    println!("CallPlt {}, 0x{:08x}", v, v);

                    let hi = (v + 0x800) >> 12;
                    let lo = v - (hi << 12);

                    println!("CallPlt hi {}, 0x{:08x}", hi, hi);
                    println!("CallPlt lo {}, 0x{:08x}", lo, lo);

                    p_next.imm = lo as u32;


                    hi as u32
                },
            };

            p.imm = imm;

            println!("");
        }

        Ok(())
    }
}

pub struct TranspileMap<'a> {
    map: Vec<SectionMap<'a>>
}

struct SectionMap<'a> {
    from: &'a OpaqueSection<'a>,
    to: SectionHeader<'a>,
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum RelocationSemantics {
    PcRelHi20,
    Relax,
    PcRelLo12I,
    Jal,
    Branch,
    Hi20,
    Lo12I,
    CallPlt,
}

#[derive(Debug)]
pub(crate) struct Relocation {
    semantics: RelocationSemantics,
    offset: u32,
    addedned: i32,
    target: SymbolLocation,
}

impl Relocation {
    // Riscv psABI 󰚟8.4 
    const BRANCH: u8 = 16;
    const JAL: u8 = 17;
    const CALL_PLT: u8 = 19;
    const PCREL_HI20: u8 = 23;
    const PCREL_LO12_I: u8 = 24;
    const HI20: u8 = 26;
    const LO12_I: u8 = 27;
    const RELAX: u8 = 51;

    pub fn decode(loader: &RiscvLoader, relocation: elf::relocation::Elf32_Rela, r_link: RLink) -> Result<Self, String> {
        assert!(relocation.r_addend == 0, "Not yet supporting addedned.");

        let r_type = RType(relocation.r_info as u8);
        let r_sym = relocation.r_info >> 8;

        let semantics = match r_type.0 {
            Self::BRANCH => RelocationSemantics::Branch,
            Self::JAL => RelocationSemantics::Jal,
            Self::CALL_PLT => RelocationSemantics::CallPlt,
            Self::PCREL_HI20 => RelocationSemantics::PcRelHi20,
            Self::PCREL_LO12_I => RelocationSemantics::PcRelLo12I,
            Self::HI20 => RelocationSemantics::Hi20,
            Self::LO12_I => RelocationSemantics::Lo12I,
            Self::RELAX => { 
                return Ok(Relocation {
                    semantics: RelocationSemantics::Relax,
                    offset: 0,
                    addedned: 0,
                    target: SymbolLocation::empty()
                });
            },
            _ => Err(format!("Unsupported relocation type: {}.", r_type.0))?
        };

        // loader.relocations()
        //
        // println!("rela: {:?}", relocation);
        // println!("r_type: {:?}, r_sym {}", r_type, r_sym);

        let symbol = loader.symbol(r_sym, r_link)?;

        Ok(Relocation {
            semantics,
            offset: relocation.r_offset,
            addedned: relocation.r_addend,
            target: symbol,
        })
    }
}


