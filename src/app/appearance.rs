use super::BookTrackerApp;
use eframe::egui;

impl BookTrackerApp {
    // ========================================
    // 应用界面样式
    // ========================================

    pub(super) fn apply_style(&self, context: &egui::Context) {
        let mut visuals = egui::Visuals::dark();

        let [r, g, b] = self.config.text_color;

        let text_color = egui::Color32::from_rgb(r, g, b);

        let [r, g, b] = self.config.input_color;

        let input_color = egui::Color32::from_rgb(r, g, b);

        visuals.override_text_color = Some(text_color);

        visuals.extreme_bg_color = input_color;

        visuals.widgets.noninteractive.bg_fill = input_color;

        visuals.widgets.inactive.bg_fill = input_color;

        visuals.widgets.hovered.bg_fill = input_color;

        visuals.widgets.active.bg_fill = input_color;

        visuals.selection.bg_fill = self.theme_color();

        context.set_visuals(visuals);
    }

    // ========================================
    // 绘制背景图片
    // ========================================

    pub(super) fn draw_background(&self, ui: &mut egui::Ui) {
        let Some(texture) = &self.background_texture else {
            return;
        };

        let rect = ui.max_rect();

        let image_size = texture.size_vec2();
        let panel_size = rect.size();

        if panel_size.x <= 0.0 || panel_size.y <= 0.0 {
            return;
        }

        let image_aspect = image_size.x / image_size.y;

        let panel_aspect = panel_size.x / panel_size.y;

        // 保持背景图片原始比例
        let uv = if image_aspect > panel_aspect {
            let visible_width = panel_aspect / image_aspect;

            let left = (1.0 - visible_width) * 0.5;

            egui::Rect::from_min_max(egui::pos2(left, 0.0), egui::pos2(left + visible_width, 1.0))
        } else {
            let visible_height = image_aspect / panel_aspect;

            let top = (1.0 - visible_height) * 0.5;

            egui::Rect::from_min_max(egui::pos2(0.0, top), egui::pos2(1.0, top + visible_height))
        };

        // 绘制背景图片
        ui.painter()
            .image(texture.id(), rect, uv, egui::Color32::WHITE);

        // 绘制背景遮罩
        let alpha = (self.config.background_opacity * 255.0) as u8;

        ui.painter().rect_filled(
            rect,
            0.0,
            egui::Color32::from_rgba_unmultiplied(0, 0, 0, alpha),
        );
    }

    // ========================================
    // 用户信息与外观设置
    // ========================================

    pub(super) fn draw_appearance(&mut self, ui: &mut egui::Ui, context: &egui::Context) {
        let mut changed = false;

        // 阅读清单标题
        ui.heading(format!("{}的阅读清单", self.config.username));

        ui.separator();

        // ====================================
        // 用户信息板块
        // ====================================

        ui.horizontal(|ui| {
            // 用户头像
            if let Some(texture) = &self.avatar_texture {
                ui.image((texture.id(), egui::vec2(64.0, 64.0)));
            }

            ui.vertical(|ui| {
                // 用户名
                ui.horizontal(|ui| {
                    ui.label("用户名");

                    changed |= ui.text_edit_singleline(&mut self.config.username).changed();
                });

                // 上传头像
                if ui.button("上传头像").clicked() {
                    if let Some(path) = Self::pick_image() {
                        if let Some(texture) = Self::load_avatar_texture(context, &path) {
                            self.avatar_texture = Some(texture);

                            self.config.avatar_path = Some(path);

                            changed = true;
                        } else {
                            self.message = "头像加载失败，请选择有效图片。".to_owned();
                        }
                    }
                }
            });
        });

        ui.add_space(4.0);

        // ====================================
        // 外观设置折叠板块
        // ====================================

        egui::CollapsingHeader::new("外观设置")
            .default_open(false)
            .show(ui, |ui| {
                // 设置项之间的间距
                ui.spacing_mut().item_spacing = egui::vec2(8.0, 6.0);

                // ----------------------------
                // 1. 主题颜色
                // ----------------------------

                changed |= Self::color_setting(ui, "主题颜色", &mut self.config.theme_color);

                // ----------------------------
                // 2. 正文颜色
                // ----------------------------

                changed |= Self::color_setting(ui, "正文颜色", &mut self.config.text_color);

                // ----------------------------
                // 3. 输入框背景
                // ----------------------------

                changed |= Self::color_setting(ui, "输入框背景", &mut self.config.input_color);

                ui.add_space(4.0);
                ui.separator();
                ui.add_space(4.0);

                // ----------------------------
                // 4. 选择背景图片
                // ----------------------------

                ui.horizontal(|ui| {
                    if ui.button("选择背景图片").clicked() {
                        if let Some(path) = Self::pick_image() {
                            if let Some(texture) = Self::load_background_texture(context, &path) {
                                self.background_texture = Some(texture);

                                self.config.background_path = Some(path);

                                changed = true;
                            } else {
                                self.message = "背景图片加载失败，请选择有效图片。".to_owned();
                            }
                        }
                    }

                    if self.background_texture.is_some() {
                        ui.label("已选择背景图片");
                    }
                });

                // ----------------------------
                // 5. 背景遮罩浓度
                // ----------------------------

                ui.horizontal(|ui| {
                    ui.label("背景遮罩");

                    changed |= ui
                        .add(
                            egui::Slider::new(&mut self.config.background_opacity, 0.0..=0.9)
                                .text("浓度"),
                        )
                        .changed();
                });

                ui.add_space(4.0);
            });

        // ====================================
        // 保存用户配置
        // ====================================

        // 仅当配置发生变化时保存
        if changed {
            self.save_config();
            context.request_repaint();
        }
    }

    // ========================================
    // 通用颜色设置
    // ========================================

    fn color_setting(ui: &mut egui::Ui, label: &str, rgb: &mut [u8; 3]) -> bool {
        ui.horizontal(|ui| {
            // 固定标签宽度，使颜色选择器对齐
            ui.add_sized([88.0, 24.0], egui::Label::new(label));

            ui.color_edit_button_srgb(rgb).changed()
        })
        .inner
    }

    // ========================================
    // 图片选择对话框
    // ========================================

    fn pick_image() -> Option<String> {
        rfd::FileDialog::new()
            .add_filter("图片", &["png", "jpg", "jpeg"])
            .pick_file()
            .map(|path| path.to_string_lossy().to_string())
    }
}
