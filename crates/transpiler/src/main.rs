use util::iter::*;

use crate::transpile::TranspileBase;

mod transpile;
mod load;

fn main() {
    let mut path = std::env::current_dir().unwrap();
    path.push("sample_bins/fibonacci");

    let ld = load::RiscvLoader::load(path).unwrap();

    ld.inspect_binary();

    let transpiler = TranspileBase::new(&ld).unwrap();

    println!("{:#?}", transpiler.sections);

    let mut dst = Vec::new();
    
    let map = transpiler.emit(&mut dst).unwrap();

    transpiler.apply_relocations(&map, &mut dst);

    vm::run(&dst);

    // let rels = ld.relocations().unwrap();

    // for r in rels {
    //     println!("{:?}", r);
    //     println!("type {}, sym {}", r.r_info as u8, r.r_info >> 8);
    // }
    //
    // let iter = BytesToU32::new(ld.instructions().unwrap());
    //
    // transpile::risc(iter);
}

mod vm;

#[test]
fn playground() {
    main();

}
