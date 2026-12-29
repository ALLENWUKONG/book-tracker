use super::BookTrackerApp;
use eframe::egui;

impl BookTrackerApp {
    // 加载背景图片
    pub(super) fn load_background_texture(
        context: &egui::Context,
        path: &str,
    ) -> Option<egui::TextureHandle> {
        Self::load_texture(context, path, "background", None)
    }

    // 加载头像
    pub(super) fn load_avatar_texture(
        context: &egui::Context,
        path: &str,
    ) -> Option<egui::TextureHandle> {
        Self::load_texture(context, path, "avatar", Some(256))
    }

    // 通用图片加载
    fn load_texture(
        context: &egui::Context,
        path: &str,
        name: &str,
        max_size: Option<u32>,
    ) -> Option<egui::TextureHandle> {
        let image = image::open(path).ok()?;

        let image = match max_size {
            Some(size) => image.thumbnail(size, size),
            None => image,
        };

        let image = image.to_rgba8();

        let size = [image.width() as usize, image.height() as usize];

        let pixels = image.into_raw();

        let color_image = egui::ColorImage::from_rgba_unmultiplied(size, &pixels);

        Some(context.load_texture(name, color_image, egui::TextureOptions::LINEAR))
    }
}
