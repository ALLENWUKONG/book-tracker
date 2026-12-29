use super::BookTrackerApp;
use eframe::egui;

impl BookTrackerApp {
    // ========================================
    // 绘制列表视图
    // ========================================

    pub(super) fn draw_list_view(&mut self, ui: &mut egui::Ui) {
        self.draw_search_bar(ui);

        ui.add_space(6.0);

        let mut delete_index = None;

        let query = self.search_query.trim().to_lowercase();

        // 仅保留横向滚动
        // 纵向滚动由 app.rs 统一管理
        egui::ScrollArea::horizontal()
            .id_salt("book_list_horizontal")
            .auto_shrink([false, true])
            .show(ui, |ui| {
                egui::Grid::new("book_table")
                    .striped(true)
                    .spacing([16.0, 10.0])
                    .min_col_width(80.0)
                    .show(ui, |ui| {
                        // 表头
                        for title in ["序号", "书名", "作者", "类型", "阅读日期", "操作"]
                        {
                            ui.strong(title);
                        }

                        ui.end_row();

                        for _ in 0..6 {
                            ui.separator();
                        }

                        ui.end_row();

                        let mut row_number = 0;

                        for (index, book) in self.books.iter().enumerate() {
                            // 分类筛选
                            if !self.selected_category.is_empty()
                                && book.category != self.selected_category
                            {
                                continue;
                            }

                            // 关键词筛选
                            if !query.is_empty()
                                && !book.title.to_lowercase().contains(&query)
                                && !book.author.to_lowercase().contains(&query)
                                && !book.category.to_lowercase().contains(&query)
                            {
                                continue;
                            }

                            row_number += 1;

                            ui.label(row_number.to_string());

                            ui.label(&book.title);

                            ui.label(if book.author.is_empty() {
                                "-"
                            } else {
                                &book.author
                            });

                            ui.label(&book.category);

                            ui.label(if book.read_date.is_empty() {
                                "-"
                            } else {
                                &book.read_date
                            });

                            if ui.small_button("删除").clicked() {
                                delete_index = Some(index);
                            }

                            ui.end_row();
                        }
                    });
            });

        // 执行删除操作
        if let Some(index) = delete_index {
            self.delete_book(index);

            ui.ctx().request_repaint();
        }
    }

    // ========================================
    // 绘制检索框
    // ========================================

    fn draw_search_bar(&mut self, ui: &mut egui::Ui) {
        ui.horizontal_wrapped(|ui| {
            ui.label("🔍 检索书籍：");

            ui.text_edit_singleline(&mut self.search_query);

            if !self.search_query.is_empty() && ui.button("清空").clicked() {
                self.search_query.clear();
            }
        });
    }

    // ========================================
    // 删除书籍
    // ========================================

    fn delete_book(&mut self, index: usize) {
        if index >= self.books.len() {
            return;
        }

        let removed_book = self.books.remove(index);

        match self.save_books() {
            Ok(()) => {
                self.message = "书籍已删除。".to_owned();

                // 当前分类没有书籍后返回全部分类
                if !self
                    .books
                    .iter()
                    .any(|book| book.category == self.selected_category)
                {
                    self.selected_category.clear();
                }
            }

            Err(error) => {
                // 保存失败时恢复书籍
                self.books.insert(index, removed_book);

                self.message = format!("删除失败：{error}");
            }
        }
    }
}
