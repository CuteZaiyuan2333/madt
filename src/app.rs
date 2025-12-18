use eframe::egui;
use std::path::PathBuf;
use image::DynamicImage;
use std::sync::mpsc;
use std::thread;

pub struct ResourceExtractorApp {
    jar_path: PathBuf,
    export_path: PathBuf,
    status: String,
    preview_images: Vec<DynamicImage>,
    texture_handles: Vec<egui::TextureHandle>,
    processing: bool,
    receiver: Option<mpsc::Receiver<Result<(Vec<DynamicImage>, PathBuf), String>>>,
}

impl Default for ResourceExtractorApp {
    fn default() -> Self {
        Self {
            jar_path: PathBuf::new(),
            export_path: PathBuf::new(),
            status: "Please select JAR file and export path".to_string(),
            preview_images: Vec::new(),
            texture_handles: Vec::new(),
            processing: false,
            receiver: None,
        }
    }
}

impl eframe::App for ResourceExtractorApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // 检查是否有后台线程结果需要处理
        if let Some(ref mut receiver) = self.receiver {
            if let Ok(result) = receiver.try_recv() {
                self.receiver = None;
                self.processing = false;
                
                match result {
                    Ok((images, _config_path)) => {
                        self.preview_images = images;
                        self.texture_handles.clear(); // 清除旧纹理缓存
                        self.status = format!("Processing completed! Generated {} atlases and config file", self.preview_images.len());
                    }
                    Err(e) => {
                        self.status = format!("Processing failed: {}", e);
                    }
                }
                ctx.request_repaint();
            }
        }
        
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("minecraft assets draw tool");
            ui.separator();

            // JAR file selection
            ui.label("JAR File Path:");
            ui.horizontal(|ui| {
                ui.text_edit_singleline(&mut self.jar_path.to_string_lossy());
                if ui.button("Browse...").clicked() {
                    self.select_jar_file();
                }
            });

            // Export path selection
            ui.label("Export Path:");
            ui.horizontal(|ui| {
                ui.text_edit_singleline(&mut self.export_path.to_string_lossy());
                if ui.button("Browse...").clicked() {
                    self.select_export_path();
                }
            });

            ui.separator();

            // Control button
            let button_text = if self.processing {
                "Processing..."
            } else {
                "Extract Block Textures"
            };
            
            if ui.button(button_text).clicked() && !self.processing {
                if self.jar_path.exists() && self.export_path.exists() {
                    self.processing = true;
                    self.status = "Processing...".to_string();
                    ctx.request_repaint();
                    
                    // 创建通道用于线程通信
                    let (sender, receiver) = mpsc::channel();
                    let jar_path = self.jar_path.clone();
                    let export_path = self.export_path.clone();
                    
                    // 启动后台线程处理JAR文件
                    thread::spawn(move || {
                        let result = crate::jar_processor::process_jar(&jar_path, &export_path);
                        // 将错误转换为字符串，确保线程安全
                        let result_str = result.map_err(|e| e.to_string());
                        sender.send(result_str).unwrap();
                    });
                    
                    // 保存接收器，用于后续检查结果
                    self.receiver = Some(receiver);
                } else {
                    self.status = "Please ensure JAR file and export path are valid".to_string();
                }
            }

            // Status information
            ui.label(&self.status);

            ui.separator();

            // Preview area
            if !self.preview_images.is_empty() {
                // 如果纹理缓存为空，生成纹理
                if self.texture_handles.is_empty() {
                    for (i, img) in self.preview_images.iter().enumerate() {
                        let rgba = img.to_rgba8();
                        let color_image = egui::ColorImage::from_rgba_unmultiplied(
                            [rgba.width() as _, rgba.height() as _],
                            rgba.as_flat_samples().as_slice(),
                        );
                        let texture = ctx.load_texture(
                            format!("atlas_{}", i),
                            color_image,
                            Default::default()
                        );
                        self.texture_handles.push(texture);
                    }
                }
                
                ui.label("Generated Atlases Preview:");
                egui::ScrollArea::horizontal().show(ui, |ui| {
                    ui.horizontal(|ui| {
                        for (i, texture) in self.texture_handles.iter().enumerate() {
                            ui.group(|ui| {
                                ui.label(format!("Atlas {}", i + 1));
                                ui.image(texture);
                            });
                        }
                    });
                });
            }
        });
    }
}

impl ResourceExtractorApp {
    fn select_jar_file(&mut self) {
        if let Some(path) = rfd::FileDialog::new()
            .add_filter("JAR Files", &["jar"])
            .add_filter("ZIP Files", &["zip"])
            .pick_file()
        {
            self.jar_path = path;
        }
    }

    fn select_export_path(&mut self) {
        if let Some(path) = rfd::FileDialog::new().pick_folder() {
            self.export_path = path;
        }
    }
}