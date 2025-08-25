use std::{env, fs, path::Path};

use anyhow::Result;

mod epub;
mod tool;


fn main() -> Result<()>{
    let cur_path = env::current_dir().unwrap();
    let in_folder = Path::new("in");
    if !in_folder.exists() {
        println!("nothing in input folder : {:?}", cur_path.join(in_folder));
        return Ok(());
    }
    let out_folder = Path::new("out");
    if !out_folder.exists() {
        fs::create_dir(out_folder).unwrap();
    }

    let entries = fs::read_dir(in_folder)?;
    for entry in entries {
        let entry = entry?.path();
        if epub::is_epub_file(&entry)? {
            epub::convert_cbz(&entry, out_folder)?;
        }
    }

    Ok(())
}
