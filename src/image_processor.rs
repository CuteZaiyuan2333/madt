use image::{DynamicImage, RgbaImage, ImageBuffer, Rgba, GenericImageView};

// 小图尺寸（我的世界方块贴图通常是16x16）
pub const TILE_SIZE: u32 = 16;
// 大图尺寸
pub const ATLAS_SIZE: u32 = 512;
// 每个大图可以容纳的小图数量（每行/每列的数量）
pub const TILES_PER_ROW: u32 = ATLAS_SIZE / TILE_SIZE;

// 16x16图片合并函数，保持原有逻辑
pub fn merge_16x16_images(textures: &[(String, DynamicImage)]) -> Result<Vec<DynamicImage>, Box<dyn std::error::Error>> {
    let mut merged_images = Vec::new();
    
    // 计算需要的大图数量
    let tiles_per_atlas = (TILES_PER_ROW * TILES_PER_ROW) as usize;
    let total_atlases = if textures.len() % tiles_per_atlas == 0 {
        textures.len() / tiles_per_atlas
    } else {
        textures.len() / tiles_per_atlas + 1
    };
    
    for atlas_index in 0..total_atlases {
        // 创建新的大图
        let mut atlas = ImageBuffer::new(ATLAS_SIZE, ATLAS_SIZE);
        
        // 填充大图背景为透明
        for x in 0..ATLAS_SIZE {
            for y in 0..ATLAS_SIZE {
                atlas.put_pixel(x, y, Rgba([0, 0, 0, 0]));
            }
        }
        
        // 计算当前大图需要处理的小图范围
        let start_index = atlas_index * tiles_per_atlas;
        let end_index = std::cmp::min(start_index + tiles_per_atlas, textures.len());
        
        // 将小图绘制到大图上
        for (i, (_, img)) in textures[start_index..end_index].iter().enumerate() {
            let tile_index = i as u32;
            let row = tile_index / TILES_PER_ROW;
            let col = tile_index % TILES_PER_ROW;
            
            let x = col * TILE_SIZE;
            let y = row * TILE_SIZE;
            
            // 将小图复制到大图的对应位置
            copy_image_to_atlas(&mut atlas, img, x, y)?;
        }
        
        // 将ImageBuffer转换为DynamicImage
        merged_images.push(DynamicImage::ImageRgba8(atlas));
    }
    
    Ok(merged_images)
}

// 动画图片合并函数，保持原分辨率
pub fn merge_animation_images(textures: &[(String, DynamicImage)]) -> Result<Option<DynamicImage>, Box<dyn std::error::Error>> {
    if textures.is_empty() {
        return Ok(None);
    }
    
    // 创建新的大图
    let mut atlas = ImageBuffer::new(ATLAS_SIZE, ATLAS_SIZE);
    
    // 填充大图背景为透明
    for x in 0..ATLAS_SIZE {
        for y in 0..ATLAS_SIZE {
            atlas.put_pixel(x, y, Rgba([0, 0, 0, 0]));
        }
    }
    
    // 简单的布局算法：从左到右，从上到下排列，不重叠
    let mut current_x = 0;
    let mut current_y = 0;
    let mut max_height_in_row = 0;
    
    for (_, img) in textures {
        let (width, height) = img.dimensions();
        
        // 检查当前行是否能容纳图片
        if current_x + width > ATLAS_SIZE {
            // 换行
            current_x = 0;
            current_y += max_height_in_row;
            max_height_in_row = 0;
        }
        
        // 检查是否超出大图高度
        if current_y + height > ATLAS_SIZE {
            // 简单处理：忽略超出的图片
            continue;
        }
        
        // 将图片复制到大图的对应位置
        copy_image_to_atlas(&mut atlas, img, current_x, current_y)?;
        
        // 更新当前位置
        current_x += width;
        if height > max_height_in_row {
            max_height_in_row = height;
        }
    }
    
    Ok(Some(DynamicImage::ImageRgba8(atlas)))
}

fn copy_image_to_atlas(atlas: &mut RgbaImage, img: &DynamicImage, x_offset: u32, y_offset: u32) -> Result<(), Box<dyn std::error::Error>> {
    let img_rgba = img.to_rgba8();
    
    for (x, y, pixel) in img_rgba.enumerate_pixels() {
        if x + x_offset < ATLAS_SIZE && y + y_offset < ATLAS_SIZE {
            atlas.put_pixel(x + x_offset, y + y_offset, *pixel);
        }
    }
    
    Ok(())
}

// 获取图片在大图中的坐标信息（供配置文件生成使用）
pub fn get_tile_coordinates(index: usize) -> (u32, u32) {
    let tile_index = index as u32;
    let row = tile_index / TILES_PER_ROW;
    let col = tile_index % TILES_PER_ROW;
    (row, col)
}