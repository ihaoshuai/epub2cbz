use crate::tool;

use std::{fs::File, io::Read, path::Path};

use anyhow::{anyhow, Context, Result};
use regex::Regex;
use zip::{ZipArchive, ZipWriter};


pub fn convert_cbz(epub_path: impl AsRef<Path>, out_folder: impl AsRef<Path>) -> Result<()> {
    let epub_path = epub_path.as_ref();
    let out_folder = out_folder.as_ref();

    //解析epub
    let mut epub = parse_epub(epub_path)?;

    //获取图片列表
    let img_vec = get_img_vec(&mut epub)?;

    //创建cbz文件
    let mut cbz_name = epub_path.file_stem().unwrap().to_str().unwrap().to_string();
    cbz_name.push_str(".cbz");
    let cbz_path = out_folder.join(cbz_name);
    let cbz_file = tool::create_file_with_backup(cbz_path)?;

    //将图片列表复制到cbz文件
    let mut cbz_file = ZipWriter::new(cbz_file);
    let width = tool::get_width(img_vec.len());
    for (i, s) in img_vec.iter().enumerate() {
        let new_name = tool::get_rename(s, format!("{:01$}", i, width));
        let target_img = epub.by_name(&s)?;
        cbz_file.raw_copy_file_rename(target_img, new_name)?;
    }

    Ok(())
}



fn parse_epub(path: &Path) -> Result<ZipArchive<File>>{
    if !path.exists() {
        return Err(anyhow!("target file is not exist : {}", path.to_str().unwrap()));
    }

    let file = File::open(path)?;
    let zip_archive = ZipArchive::new(file)?;
    
    Ok(zip_archive)
}

fn get_img_vec(epub: &mut ZipArchive<File>) -> Result<Vec<String>> {
    let mut nav_str = String::new();
    epub.by_name("vol.opf").context("fail to load vol.opf")?
            .read_to_string(&mut nav_str)?;

    let mut img_vec = Vec::new();
    let re = Regex::new(r#"<item\s+id\s*=\s*"Page_[^"]+"\s+href\s*=\s*"([^"]+)"\s+media-type="[^"]+"\s*/>"#).unwrap();
    for s in nav_str.lines() {
        if let Some(capture) = re.captures(s.trim()) {
            let html_path = capture.get(1).unwrap().as_str();
            match find_img_path(epub, html_path) {
                Ok(img_path) => {
                    if img_path.contains("cover") {
                        img_vec.insert(0, img_path);
                    }else {
                        img_vec.push(img_path);
                    }                
                },
                Err(e) => {
                    println!("catch a error : {}", e);
                }
            }

        }
    }

    Ok(img_vec)
}

fn find_img_path(epub: &mut ZipArchive<File>, html_path: &str) -> Result<String> {
    let mut html_str = String::new();
    epub.by_name(html_path)
            .context(anyhow!("cannot find html file : {}", html_path))?
            .read_to_string(&mut html_str)?;

    let re = Regex::new(r#"<img\s+src\s*=\s*"../([^"]+)"\s+alt\s*=\s*"[^"]+"\s+class\s*=\s*"[^"]+".*?/>"#).unwrap();
    for s in html_str.lines() {
        if let Some(capture) = re.captures(s.trim()) {
            let img_path = capture.get(1).unwrap().as_str();
            return Ok(img_path.to_string());
        }
    }
    
    Err(anyhow!("cannot find img path in html file : {}", html_path))
}

pub fn is_epub_file(path: impl AsRef<Path>) -> Result<bool> {
    let path = path.as_ref();

    if !path.is_file() {
        return Ok(false);
    }
    
    // 1. 先检查文件扩展名是否为 .epub
    let has_epub_ext = path
        .extension()
        .and_then(|ext| ext.to_str())
        .map_or(false, |ext| ext.eq_ignore_ascii_case("epub"));
    
    if !has_epub_ext {
        return Ok(false);
    }
    
    // 2. 检查文件头是否符合ZIP格式（EPUB基于ZIP）
    // ZIP文件的前4字节为 50 4B 03 04（十六进制）
    let mut file = File::open(path)?;
    let mut header = [0u8; 4];
    let bytes_read = file.read(&mut header)?;
    
    // 确保读取到了完整的4字节文件头
    if bytes_read < 4 {
        return Ok(false);
    }
    
    // 验证ZIP文件签名
    Ok(header == [0x50, 0x4B, 0x03, 0x04])
}