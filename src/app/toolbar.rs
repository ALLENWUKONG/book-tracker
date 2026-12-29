use super::BookTrackerApp;
use crate::markdown;

use eframe::egui;
use std::collections::BTreeMap;
use std::fs;

impl BookTrackerApp {
    // 绘制工具栏
    pub(super) fn draw_toolbar(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.selectable_value(&mut self.show_shelf, true, "书架视图");

            ui.selectable_value(&mut self.show_shelf, false, "列表视图");

            if ui.button("导出 Markdown").clicked() {
                self.export_markdown();
            }
        });

        self.draw_categories(ui);
    }

    // 分类统计与筛选
    fn draw_categories(&mut self, ui: &mut egui::Ui) {
        let mut categories: BTreeMap<&str, usize> = BTreeMap::new();

        for book in &self.books {
            *categories.entry(&book.category).or_default() += 1;
        }

        ui.horizontal_wrapped(|ui| {
            ui.selectable_value(
                &mut self.selected_category,
                String::new(),
                format!("全部类型 ({})", self.books.len()),
            );

            for (category, count) in categories {
                ui.selectable_value(
                    &mut self.selected_category,
                    category.to_owned(),
                    format!("{category} ({count})"),
                );
            }
        });
    }

    // 导出 Markdown 文件
    fn export_markdown(&mut self) {
        let Some(path) = rfd::FileDialog::new()
            .add_filter("Markdown 文件", &["md"])
            .set_file_name("reading_list.md")
            .save_file()
        else {
            return;
        };

        let content = markdown::render(&self.config.username, &self.books);

        match fs::write(&path, content) {
            Ok(()) => {
                self.message = format!("已导出：{}", path.display());
            }

            Err(error) => {
                self.message = format!("导出失败：{error}");
            }
        }
    }
}
