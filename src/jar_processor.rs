use std::path::PathBuf;
use std::io::Read;
use zip::ZipArchive;
use image::{DynamicImage, ImageFormat, GenericImageView};
use std::fs::File;

use crate::image_processor;
use crate::config;

pub fn process_jar(jar_path: &PathBuf, export_path: &PathBuf) -> Result<(Vec<DynamicImage>, PathBuf), Box<dyn std::error::Error>> {
    // 打开JAR文件
    let file = File::open(jar_path)?;
    let mut archive = ZipArchive::new(file)?;

    // 提取block贴图
    let block_textures = extract_block_textures(&mut archive)?;
    
    // 分类图片：16x16和非16x16
    let (mut normal_textures, animation_textures): (Vec<_>, Vec<_>) = block_textures.into_iter()
        .partition(|(_, img)| {
            let (width, height) = img.dimensions();
            width == 16 && height == 16
        });
    
    // 对16x16图片按文件名排序
    normal_textures.sort_by_key(|(filename, _)| filename.to_lowercase());
    
    // 合并16x16图片
    let normal_atlases = image_processor::merge_16x16_images(&normal_textures)?;
    
    // 合并动画图片
    let mut animation_atlas = image_processor::merge_animation_images(&animation_textures)?;
    
    // 生成配置文件
    let config_path = config::generate_config(&normal_textures, &animation_textures, export_path)?;
    
    // 保存生成的大图
    for (i, img) in normal_atlases.iter().enumerate() {
        let img_path = export_path.join(format!("blocks_{}.png", i));
        img.save_with_format(img_path, ImageFormat::Png)?;
    }
    
    // 返回所有生成的图集
    let mut all_atlases = normal_atlases;
    
    // 保存动画图集并添加到返回列表
    if let Some(img) = animation_atlas.take() {
        let img_path = export_path.join("animations.png");
        img.save_with_format(img_path, ImageFormat::Png)?;
        all_atlases.push(img);
    }
    
    Ok((all_atlases, config_path))
}

fn extract_block_textures(archive: &mut ZipArchive<File>) -> Result<Vec<(String, DynamicImage)>, Box<dyn std::error::Error>> {
    let mut block_textures = Vec::new();
    
    for i in 0..archive.len() {
        let mut file = archive.by_index(i)?;
        let path = file.enclosed_name().ok_or("Failed to get file name")?;
        
        // 检查是否为block目录下的png文件
        if path.starts_with("assets/minecraft/textures/block") {
            if let Some(ext) = path.extension() {
                if ext == "png" {
                    // 获取文件名（不包含路径）
                    let filename = path.file_name().ok_or("Failed to get file name")?.to_str().unwrap().to_string();
                    
                    // 读取图片内容
                    let mut buffer = Vec::new();
                    file.read_to_end(&mut buffer)?;
                    
                    // 解码图片
                    let img = image::load_from_memory(&buffer)?;
                    
                    block_textures.push((filename, img));
                }
            }
        }
    }
    
    Ok(block_textures)
}