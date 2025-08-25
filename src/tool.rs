use std::{fs::File, path::{Path, PathBuf}};

use anyhow::{anyhow, Result};

pub fn create_file_with_backup(path: impl AsRef<Path>) -> Result<File> {
    let path = path.as_ref();
    
    // 如果文件不存在，直接创建
    if !path.exists() {
        return Ok(File::create(path)?);
    }
    
    // 解析文件名和扩展名
    let file_stem = path.file_stem()
        .and_then(|stem| stem.to_str())
        .ok_or_else(|| std::io::Error::new(std::io::ErrorKind::InvalidInput, "无效的文件名"))?;
    
    let extension = path.extension()
        .and_then(|ext| ext.to_str());
    
    let parent_dir = path.parent().unwrap_or_else(|| Path::new("."));
    
    // 循环查找可用的文件名（file_1, file_2, ...）
    for i in 1.. {
        // 构建新文件名（带数字后缀）
        let new_stem = format!("{}_{}", file_stem, i);
        
        // 拼接完整路径
        let mut new_path = PathBuf::from(parent_dir);
        new_path.push(match extension {
            Some(ext) => format!("{}.{}", new_stem, ext),
            None => new_stem,
        });
        
        // 检查新路径是否存在，不存在则创建
        if !new_path.exists() {
            return Ok(File::create(new_path)?);
        }
    }
    
    Err(anyhow!("fail to create file"))
    
}


pub fn get_rename(old_name: impl AsRef<Path>, new_name: String) -> String {
    let old_name = old_name.as_ref();
    let ext = old_name.extension().unwrap().to_str().unwrap();
    format!("{}.{}", new_name, ext)
} 

pub fn get_width(mut len: usize) -> usize {
    if len == 0 {
        return 1;
    }
    let mut width = 0;
    while len > 0 {
        len /= 10;
        width += 1;
    }
    width
}