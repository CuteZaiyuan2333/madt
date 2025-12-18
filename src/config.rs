use std::path::PathBuf;
use std::fs::File;
use std::io::Write;
use toml::{Value, map::Map};
use super::image_processor;
use image::{DynamicImage, GenericImageView};

pub fn generate_config(
    normal_textures: &[(String, DynamicImage)],
    animation_textures: &[(String, DynamicImage)],
    export_path: &PathBuf
) -> Result<PathBuf, Box<dyn std::error::Error>> {
    let mut config = Value::Table(Map::new());
    
    // 处理16x16普通图片配置
    let mut normal_textures_array = Vec::new();
    
    for (index, (filename, _)) in normal_textures.iter().enumerate() {
        let (row, col) = image_processor::get_tile_coordinates(index);
        let atlas_index = index / (image_processor::TILES_PER_ROW * image_processor::TILES_PER_ROW) as usize;
        
        // 创建单个纹理的配置
        let mut texture_entry = Map::new();
        texture_entry.insert("filename".to_string(), Value::String(filename.clone()));
        texture_entry.insert("atlas_index".to_string(), Value::Integer(atlas_index as i64));
        texture_entry.insert("row".to_string(), Value::Integer(row as i64));
        texture_entry.insert("col".to_string(), Value::Integer(col as i64));
        texture_entry.insert("width".to_string(), Value::Integer(16));
        texture_entry.insert("height".to_string(), Value::Integer(16));
        texture_entry.insert("atlas_name".to_string(), Value::String("blocks".to_string()));
        
        normal_textures_array.push(Value::Table(texture_entry));
    }
    
    // 处理动画图片配置
    let mut animation_textures_array = Vec::new();
    
    // 简单的布局算法，与merge_animation_images保持一致
    let mut current_x = 0;
    let mut current_y = 0;
    let mut max_height_in_row = 0;
    
    for (filename, img) in animation_textures {
        let (width, height) = img.dimensions();
        
        // 检查当前行是否能容纳图片
        if current_x + width > image_processor::ATLAS_SIZE {
            // 换行
            current_x = 0;
            current_y += max_height_in_row;
            max_height_in_row = 0;
        }
        
        // 检查是否超出大图高度
        if current_y + height > image_processor::ATLAS_SIZE {
            // 简单处理：忽略超出的图片
            continue;
        }
        
        // 创建单个纹理的配置
        let mut texture_entry = Map::new();
        texture_entry.insert("filename".to_string(), Value::String(filename.clone()));
        texture_entry.insert("atlas_index".to_string(), Value::Integer(0));
        texture_entry.insert("x".to_string(), Value::Integer(current_x as i64));
        texture_entry.insert("y".to_string(), Value::Integer(current_y as i64));
        texture_entry.insert("width".to_string(), Value::Integer(width as i64));
        texture_entry.insert("height".to_string(), Value::Integer(height as i64));
        texture_entry.insert("atlas_name".to_string(), Value::String("animations".to_string()));
        
        animation_textures_array.push(Value::Table(texture_entry));
        
        // 更新当前位置
        current_x += width;
        if height > max_height_in_row {
            max_height_in_row = height;
        }
    }
    
    // 设置配置文件的内容
    config.as_table_mut().unwrap().insert("normal_textures".to_string(), Value::Array(normal_textures_array));
    config.as_table_mut().unwrap().insert("animation_textures".to_string(), Value::Array(animation_textures_array));
    config.as_table_mut().unwrap().insert("tile_size".to_string(), Value::Integer(image_processor::TILE_SIZE as i64));
    config.as_table_mut().unwrap().insert("atlas_size".to_string(), Value::Integer(image_processor::ATLAS_SIZE as i64));
    config.as_table_mut().unwrap().insert("tiles_per_row".to_string(), Value::Integer(image_processor::TILES_PER_ROW as i64));
    
    // 保存配置文件
    let config_path = export_path.join("blocks.toml");
    let mut file = File::create(&config_path)?;
    file.write_all(toml::to_string_pretty(&config)?.as_bytes())?;
    
    Ok(config_path)
}