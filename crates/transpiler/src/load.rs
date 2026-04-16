///! ELF spec: https://refspecs.linuxfoundation.org/elf/gabi4+/contents.html

use std::{panic::Location, path::{Path, PathBuf}, slice::Iter};

use elf::{endian::{AnyEndian, EndianParse}, file::Class, note::{Note, NoteGnuBuildId}, relocation::Elf32_Rela, section::SectionHeader, *};

use crate::TypedBytesRead;


/// We're expecting a specific assembly, so we can hardcode the sections.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum SectionId {
    None,
    Absolute,
    Text,
    RelaText,
    Data,
    Stack,
    RoData,
}

impl SectionId {
    pub fn from_s_name(name: &str) -> Result<Self, String> {
        Ok(match name {
            ".data" => SectionId::Data,
            ".text" => SectionId::Text,
            ".rela.text" => SectionId::RelaText,
            ".rodata" => SectionId::RoData,
            ".stack" => SectionId::Stack,
            _ => Err(format!("Unknown section name {}", name))?
        })
    }
}


pub(crate) struct Symbol<K> {
    pub symbol_data: K,
    pub source_location: SymbolLocation,
}

/// Describes a location of a symbol in relation to it's section
#[derive(Debug)]
pub(crate) struct SymbolLocation {
    /// An offset within the section.
    pub offset_rel: u64,
    /// An offset in the VA.
    pub offset_abs: u64,
    /// An offset in the file.
    pub offset_file: u64,
    /// The section that symbol lives in.
    pub section: SectionId,
}

impl SymbolLocation {
    pub(crate) fn empty() -> Self {
        Self { offset_rel: 0, offset_abs: 0, section: SectionId::None, offset_file: 0 }
    }
}

impl<K> Symbol<K> {
    pub(crate) fn new(symbol_data: K, location: SymbolLocation) -> Self {
        Self {
            symbol_data,
            source_location: location,
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct RLink(pub u32);

#[derive(Debug, Clone, Copy)]
pub struct RType(pub u8);

pub struct RiscvLoader {
    file_bytes: Vec<u8>,
}

impl RiscvLoader {
    fn minimal_parse(& self) -> Result<ElfBytes<'_, AnyEndian>, String> {
        let slice = self.file_bytes.as_slice();
        let file = ElfBytes::<endian::AnyEndian>::minimal_parse(slice).map_err(|x| x.to_string())?;

        Ok(file)

    }

    pub fn load(path: PathBuf) -> Result<Self, String> {
        let file_data = std::fs::read(path).map_err(|x| x.to_string())?;
        Ok(Self { file_bytes: file_data })
    }

    pub fn inspect_binary(&self) -> Result<(), String> {
        let elf = self.minimal_parse()?;

        let (shdrs_opt, strtab_opt) = elf
            .section_headers_with_strtab()
            .expect("shdrs offsets should be valid");

        let (shdrs, strtab) = (
            shdrs_opt.expect("Should have shdrs"),
            strtab_opt.expect("Should have strtab")
        );

        assert!(elf.ehdr.class == Class::ELF32, "We expect 32 bit elf.");

        println!("Header: {:#?}", elf.ehdr);

        println!("Sections:");

        for ele in shdrs {
            let sname = strtab.get(ele.sh_name as usize).expect("failed to get section name");

            println!(" - \"{}\"", sname);
            println!("   size: 0x{:08x}, {}", ele.sh_size, ele.sh_size);
            println!("   VA  : 0x{:08x}", ele.sh_addr);
            println!("   off : 0x{:08x}", ele.sh_offset);
        }

        Ok(())
    }

    /// Spec: https://refspecs.linuxfoundation.org/elf/gabi4+/ch4.reloc.html
    pub fn relocations(&self) -> Result<Option<(RLink, TypedBytesRead<Elf32_Rela>)>, String> {
        let elf = self.minimal_parse()?;

        let h_rela_text = elf.section_header_by_name(".rela.text").map_err(|x| x.to_string())?;
        let h_rela_text = match h_rela_text {
            Some(x) => x,
            None => return Ok(None)
        };

        let (bytes, x) = elf.section_data(&h_rela_text).map_err(|x| x.to_string())?;

        let r = TypedBytesRead::from_slice(bytes);

        assert!(x.is_none());

        Ok(Some((RLink(h_rela_text.sh_link), r)))
    }

    pub fn instructions<F, I>(&self, decode: F) -> Result<impl Iterator<Item = (I, SymbolLocation)>, String>
    where
        F: Fn(u32) -> I,
    {
        let elf = self.minimal_parse()?;

        assert!(elf.ehdr.endianness.is_little());

        let h_text = elf
            .section_header_by_name(".text")
            .map_err(|x| x.to_string())?
            .expect("The binary is known to have .text");

        let (bytes, x) = elf.section_data(&h_text).map_err(|x| x.to_string())?;

        assert!(x.is_none());

        // Exposes malformed file.
        if bytes.len() % 4 != 0 {
            return Err(format!(".text section length {} is not aligned to 4-byte boundaries", bytes.len()));
        }

        let instr = bytes
            .chunks_exact(4)
            .enumerate()
            .map(move |(i, chunk)| {
                println!("isn decode {i}");

                // Convert 4 bytes to u32 (little-endian for RISC-V)
                let word = u32::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]);
                let off = i as u64 * 4;


                (decode(word), SymbolLocation {

                    offset_rel: off * 4,
                    offset_abs: off * 4 + h_text.sh_addr as u64,
                    offset_file: off * 4 + h_text.sh_offset as u64,
                    section: SectionId::Text
                })
            });

        Ok(instr)
    }

    pub(crate) fn symbol(&self, r_sym: u32, r_link: RLink) -> Result<SymbolLocation, String> {

        let elf = self.minimal_parse()?;

        // assert!(r_sym != 0, "No STN_UNDEF in bare metal.");
        assert!(elf.ehdr.e_type == abi::ET_EXEC, "We're working with a free standing assembly.");

        let (s_hdrs, s_hdrs_str) = elf.section_headers_with_strtab().unwrap();
        let s_hdrs = s_hdrs.unwrap();
        let s_hdrs_str = s_hdrs_str.unwrap();

        let (sh_sym_home, s_sym_home, s_str_home) = match s_hdrs.get(r_link.0 as usize).map_err(|x| x.to_string())? {
            sh if sh.sh_type == abi::SHT_SYMTAB => {
                let (s_sym, s_str) = elf.symbol_table().map_err(|x| x.to_string())?.expect("Symbol table must exist");
                (sh, s_sym, s_str)
            },
            sh if sh.sh_type == abi::SHT_DYNSYM => {
                let (s_dynsym, s_dstr) = 
                    elf.dynamic_symbol_table().map_err(|x| x.to_string())?.expect("Dyn symbol table must exist");
                (sh, s_dynsym, s_dstr)
            },
            _ => Err(format!("Unexpected r_link: {}", r_link.0))?
        };

        let sym = s_sym_home.get(r_sym as usize).map_err(|x| x.to_string())?;

        let s_loc = match sym.st_shndx {
            abi::SHN_UNDEF => Err(format!("Undefined symbol in exec."))?,
            abi::SHN_ABS => {
                SymbolLocation {
                    section: SectionId::Absolute,
                    offset_rel: 0,
                    offset_abs: sym.st_value,
                    offset_file: 0,
                }
            },
            x => {
                println!();
                let s_home = s_hdrs.get(x as usize).map_err(|x| x.to_string())?;
                let s_name = s_str_home.get(sym.st_name as usize).map_err(|x| x.to_string())?;
                let s_home_name = s_hdrs_str.get(s_home.sh_name as usize).map_err(|x| x.to_string())?;

                println!("rel sym: {:?}", r_sym);

                println!("sym val {:08x}", sym.st_value);
                println!("sect addr {:08x}", s_home.sh_addr);
                println!("sect off {:08x}", s_home.sh_offset);
                println!("sect size {:08x}", s_home.sh_size);

                println!("sym type {:?}", sym.st_symtype());




                println!("sym section {:?}", s_home_name);
                println!("sym name {}", s_name);

                // assert!(s_home.sh_type != abi::SHT_NOBITS, "nobits section");

                let s_loc = SymbolLocation {
                    section: SectionId::from_s_name(s_home_name)?,
                    offset_rel: sym.st_value - s_home.sh_addr,
                    offset_abs: sym.st_value,
                    offset_file: sym.st_value - s_home.sh_addr + s_home.sh_offset,
                };

                s_loc
            }
        };

        Ok(s_loc)
    }

    pub fn sections(&self) -> Result<impl Iterator<Item = (&str, SectionHeader, &[u8])>, String> {
        let elf = self.minimal_parse()?;

        let (shdrs, shstr) = elf.section_headers_with_strtab().map_err(|x| x.to_string())?;
        let shdrs = shdrs.expect("Headers must be present.");
        let shstr = shstr.expect("Strtab for headers must be present.");

        Ok(shdrs.iter().map(move |x| {
            let name = shstr.get(x.sh_name as usize).expect("Name for a section must exist.");

            let (data, hc) = elf.section_data(&x).expect("Section must have data.");

            assert!(hc.is_none(), "We don't use compression.");

            (name, x, data)
        }))
    }
}

// pub fn load(path: PathBuf) -> () {
//     let file_data = std::fs::read(path).expect("Could not read file.");
//     let slice = file_data.as_slice();
//     let file = ElfBytes::<endian::AnyEndian>::minimal_parse(slice).expect("Open test1");
//     // let st = file.symbol_table().unwrap().unwrap();
//     let (sh, str_tab) = file.section_headers_with_strtab().unwrap();
//     let sh = sh.unwrap();
//     let str_tab = str_tab.unwrap();
//
//     println!("sect heads");
//     for ele in sh.iter() {
//         let name_ix = ele.sh_name;
//         let size = ele.sh_size;
//
//         println!("{}: s: 0x{:08x}", str_tab.get(name_ix as usize).unwrap(), size);
//
//     }
//
//     println!("");
//
//     let segments = file.segments().unwrap();
//
// }

#[cfg(test)]
mod tests {
    #[test]
    fn playground() {
        let mut path = std::env::current_dir().unwrap();
        path.push("sample_bins/app");

        println!("{:?}", path);

        // super::load(path);
    }
}

