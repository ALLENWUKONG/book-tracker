#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod markdown;
mod model;
mod storage;

use app::BookTrackerApp;
use eframe::egui;

fn main() -> eframe::Result<()> {
    let mut options = eframe::NativeOptions::default();

    if let Some(icon) = load_icon() {
        options.viewport.icon = Some(std::sync::Arc::new(icon));
    }

    eframe::run_native(
        "BookTree - 书屿",
        options,
        Box::new(|cc| {
            setup_fonts(&cc.egui_ctx);

            Ok(Box::new(BookTrackerApp::new(&cc.egui_ctx)?))
        }),
    )
}

// 加载应用图标
fn load_icon() -> Option<egui::IconData> {
    let image = image::load_from_memory(include_bytes!("../BookTree.ico"))
        .ok()?
        .to_rgba8();

    let (width, height) = image.dimensions();

    Some(egui::IconData {
        rgba: image.into_raw(),
        width,
        height,
    })
}

// 初始化中文字体
fn setup_fonts(context: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();

    let mut database = fontdb::Database::new();
    database.load_system_fonts();

    let chinese_font = database
        .faces()
        .find(|font| {
            font.families.iter().any(|(name, _)| {
                name.contains("Microsoft YaHei")
                    || name.contains("微软雅黑")
                    || name.contains("Noto Sans CJK SC")
                    || name.contains("SimHei")
                    || name.contains("黑体")
            })
        })
        .and_then(|font| database.with_face_data(font.id, |data, _| data.to_vec()));

    if let Some(font_data) = chinese_font {
        fonts.font_data.insert(
            "chinese".to_owned(),
            egui::FontData::from_owned(font_data).into(),
        );

        for family in [egui::FontFamily::Proportional, egui::FontFamily::Monospace] {
            fonts
                .families
                .entry(family)
                .or_default()
                .insert(0, "chinese".to_owned());
        }
    }

    context.set_fonts(fonts);
}
