use super::BookTrackerApp;
use crate::model::Book;

use eframe::egui;
use std::collections::BTreeMap;

// ========================================
// 书架样式配置
// ========================================

// 分类卡片圆角
const CARD_RADIUS: u8 = 12;

// 分类卡片背景不透明度
const CARD_ALPHA: u8 = 65;

// 卡片内部边距
const CARD_PADDING: f32 = 16.0;

// 分类卡片之间的距离
const CARD_SPACING: f32 = 14.0;

// 书籍之间的距离
const BOOK_GAP: f32 = 8.0;

// 单层书架高度
const ROW_HEIGHT: f32 = 164.0;

// 书籍最小高度
const BOOK_MIN_HEIGHT: f32 = 100.0;

// 书籍最小宽度
const BOOK_MIN_WIDTH: f32 = 38.0;

// 书架横板厚度
const SHELF_THICKNESS: f32 = 10.0;

// 复古书脊配色
const BOOK_COLORS: [[u8; 3]; 8] = [
    [69, 109, 91],   // 森林绿
    [146, 112, 78],  // 复古棕
    [100, 126, 140], // 雾霾蓝
    [133, 79, 73],   // 勃艮第红
    [94, 97, 126],   // 古典紫
    [115, 125, 78],  // 橄榄绿
    [154, 128, 84],  // 琥珀金
    [54, 87, 107],   // 深海蓝
];

impl BookTrackerApp {
    // ========================================
    // 书架主界面
    // ========================================

    pub(super) fn draw_shelf_view(&mut self, ui: &mut egui::Ui, context: &egui::Context) {
        let theme_color = self.theme_color();

        // 按分类整理书籍
        let mut categories: BTreeMap<&str, Vec<&Book>> = BTreeMap::new();

        for book in &self.books {
            if !self.selected_category.is_empty() && book.category != self.selected_category {
                continue;
            }

            categories.entry(&book.category).or_default().push(book);
        }

        let total_books: usize = categories.values().map(|books| books.len()).sum();

        // ====================================
        // 藏书阁标题
        // ====================================

        ui.add_space(6.0);

        ui.horizontal_wrapped(|ui| {
            ui.label(
                egui::RichText::new("我的藏书阁")
                    .size(23.0)
                    .strong()
                    .color(egui::Color32::from_rgb(235, 242, 233)),
            );

            ui.label(
                egui::RichText::new(format!(
                    "{} 个分类 · {} 本藏书",
                    categories.len(),
                    total_books,
                ))
                .size(12.0)
                .color(egui::Color32::from_rgb(190, 205, 193)),
            );
        });

        ui.label(
            egui::RichText::new("BOOKTREE · PERSONAL LIBRARY")
                .size(10.0)
                .color(egui::Color32::from_rgb(155, 178, 163)),
        );

        ui.add_space(8.0);

        // ====================================
        // 缩放控制栏
        // ====================================

        ui.horizontal_wrapped(|ui| {
            ui.label("书架缩放");

            if ui.small_button("－").clicked() {
                self.shelf_zoom = (self.shelf_zoom - 0.1).clamp(0.6, 2.0);
            }

            ui.add(egui::Slider::new(&mut self.shelf_zoom, 0.6..=2.0).show_value(false));

            if ui.small_button("＋").clicked() {
                self.shelf_zoom = (self.shelf_zoom + 0.1).clamp(0.6, 2.0);
            }

            ui.label(format!("{:.0}%", self.shelf_zoom * 100.0,));

            if ui.button("重置视图").clicked() {
                self.shelf_zoom = 1.0;
                self.shelf_pan = egui::Vec2::ZERO;
            }
        });

        ui.label(
            egui::RichText::new("滚轮浏览书架 · Ctrl + 滚轮缩放 · 悬停查看书籍")
                .size(11.0)
                .color(egui::Color32::from_rgb(175, 190, 180)),
        );

        ui.add_space(10.0);

        // 空书架提示
        if categories.is_empty() {
            egui::Frame::new()
                .fill(egui::Color32::from_black_alpha(CARD_ALPHA))
                .corner_radius(CARD_RADIUS)
                .inner_margin(24)
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());

                    ui.vertical_centered(|ui| {
                        ui.heading("书架暂时为空");

                        ui.label("添加一本书，开启你的阅读旅程。");
                    });
                });

            return;
        }

        // ====================================
        // Ctrl + 滚轮缩放
        // ====================================

        let shelf_region = ui.available_rect_before_wrap().intersect(ui.clip_rect());

        let pointer_inside = context.input(|input| {
            input
                .pointer
                .hover_pos()
                .is_some_and(|position| shelf_region.contains(position))
        });

        if pointer_inside {
            let (ctrl, scroll, zoom_delta) = context.input(|input| {
                (
                    input.modifiers.ctrl,
                    input.raw_scroll_delta.y,
                    input.zoom_delta(),
                )
            });

            if ctrl {
                let factor = if (zoom_delta - 1.0).abs() > 0.001 {
                    zoom_delta
                } else {
                    (scroll * 0.002).exp()
                };

                if (factor - 1.0).abs() > 0.001 {
                    self.shelf_zoom = (self.shelf_zoom * factor).clamp(0.6, 2.0);

                    // 避免缩放时页面同时滚动
                    context.input_mut(|input| {
                        input.smooth_scroll_delta.y = 0.0;
                    });

                    context.request_repaint();
                }
            }
        }

        let zoom = self.shelf_zoom;

        // ====================================
        // 绘制所有分类书架
        // ====================================

        for (category, books) in categories {
            ui.push_id(category, |ui| {
                Self::draw_category_shelf(ui, category, &books, zoom, theme_color);
            });

            ui.add_space(CARD_SPACING);
        }
    }

    // ========================================
    // 绘制分类书架卡片
    // ========================================

    fn draw_category_shelf(
        ui: &mut egui::Ui,
        category: &str,
        books: &[&Book],
        zoom: f32,
        theme_color: egui::Color32,
    ) {
        let panel_fill = egui::Color32::from_rgba_unmultiplied(10, 22, 18, CARD_ALPHA);

        egui::Frame::new()
            .fill(panel_fill)
            .corner_radius(CARD_RADIUS)
            .inner_margin(CARD_PADDING)
            .stroke(egui::Stroke::new(1.0_f32, egui::Color32::from_white_alpha(45)))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());

                // 分类标题
                ui.horizontal_wrapped(|ui| {
                    let (accent_rect, _) =
                        ui.allocate_exact_size(egui::vec2(3.0, 22.0), egui::Sense::hover());

                    ui.painter().rect_filled(accent_rect, 2, theme_color);

                    ui.label(
                        egui::RichText::new(category)
                            .size(19.0)
                            .strong()
                            .color(egui::Color32::from_rgb(235, 242, 233)),
                    );

                    ui.label(
                        egui::RichText::new(format!("{} 本藏书", books.len(),))
                            .size(12.0)
                            .color(egui::Color32::from_rgb(185, 200, 188)),
                    );
                });

                ui.add_space(6.0);

                // =================================
                // 根据窗口宽度自动计算书架层数
                // =================================

                let width = ui.available_width().max(1.0);

                let usable_width = (width - 24.0).max(1.0);

                let mut rows: Vec<Vec<&Book>> = Vec::new();

                let mut current_row = Vec::new();

                let mut occupied_width = 0.0;

                for &book in books {
                    let (book_width, _) = Self::book_dimensions(book, zoom);

                    let required_width = if current_row.is_empty() {
                        book_width
                    } else {
                        book_width + BOOK_GAP * zoom
                    };

                    // 超出宽度时自动换到下一层
                    if !current_row.is_empty() && occupied_width + required_width > usable_width {
                        rows.push(std::mem::take(&mut current_row));

                        occupied_width = 0.0;
                    }

                    if !current_row.is_empty() {
                        occupied_width += BOOK_GAP * zoom;
                    }

                    occupied_width += book_width;

                    current_row.push(book);
                }

                if !current_row.is_empty() {
                    rows.push(current_row);
                }

                // 绘制每一层书架
                for (row_index, row_books) in rows.iter().enumerate() {
                    ui.push_id(row_index, |ui| {
                        Self::draw_shelf_row(ui, row_books, zoom);
                    });
                }
            });
    }

    // ========================================
    // 绘制单层书架
    // ========================================

    fn draw_shelf_row(ui: &mut egui::Ui, books: &[&Book], zoom: f32) {
        let width = ui.available_width().max(1.0);

        let height = ROW_HEIGHT * zoom;

        let (rect, _) = ui.allocate_exact_size(egui::vec2(width, height), egui::Sense::hover());

        let painter = ui.painter_at(rect);

        let shelf_y = rect.bottom() - 20.0 * zoom;

        // ====================================
        // 木质书架横板
        // ====================================

        Self::draw_wooden_shelf(
            &painter,
            rect.left() + 2.0,
            rect.right() - 2.0,
            shelf_y,
            zoom,
        );

        // ====================================
        // 绘制书籍
        // ====================================

        let mut book_x = rect.left() + 12.0 * zoom;

        for (index, book) in books.iter().enumerate() {
            let (book_width, book_height) = Self::book_dimensions(book, zoom);

            let book_rect = egui::Rect::from_min_size(
                egui::pos2(book_x, shelf_y - book_height),
                egui::vec2(book_width, book_height),
            );

            // 书籍交互区域
            let response = ui.interact(
                book_rect,
                ui.id().with(("book", index)),
                egui::Sense::hover(),
            );

            let hovered = response.hovered();

            // 悬停时轻微上浮
            let display_rect = if hovered {
                book_rect.translate(egui::vec2(0.0, -6.0 * zoom))
            } else {
                book_rect
            };

            Self::draw_realistic_book(&painter, book, display_rect, zoom, hovered);

            // 悬停信息提示
            response.on_hover_ui(|ui| {
                ui.set_max_width(280.0);

                ui.label(
                    egui::RichText::new(format!("《{}》", book.title))
                        .size(17.0)
                        .strong(),
                );

                ui.separator();

                ui.label(format!(
                    "作者：{}",
                    if book.author.is_empty() {
                        "未知"
                    } else {
                        &book.author
                    },
                ));

                ui.label(format!(
                    "阅读日期：{}",
                    if book.read_date.is_empty() {
                        "未记录"
                    } else {
                        &book.read_date
                    },
                ));

                ui.label(format!("书籍类型：{}", book.category,));
            });

            book_x += book_width + BOOK_GAP * zoom;
        }
    }

    // ========================================
    // 绘制立体木质横板
    // ========================================

    fn draw_wooden_shelf(painter: &egui::Painter, left: f32, right: f32, y: f32, zoom: f32) {
        if right <= left {
            return;
        }

        let thickness = SHELF_THICKNESS * zoom;

        // 横板阴影
        let shadow_rect = egui::Rect::from_min_max(
            egui::pos2(left + 2.0, y + 5.0 * zoom),
            egui::pos2(right, y + thickness + 7.0 * zoom),
        );

        painter.rect_filled(shadow_rect, 4, egui::Color32::from_black_alpha(65));

        // 横板顶部
        let top_rect =
            egui::Rect::from_min_max(egui::pos2(left, y), egui::pos2(right, y + 3.0 * zoom));

        painter.rect_filled(top_rect, 1, egui::Color32::from_rgb(184, 151, 108));

        // 横板正面
        let front_rect = egui::Rect::from_min_max(
            egui::pos2(left, y + 3.0 * zoom),
            egui::pos2(right, y + thickness),
        );

        painter.rect_filled(front_rect, 2, egui::Color32::from_rgb(111, 81, 58));

        // 横板高光
        painter.line_segment(
            [egui::pos2(left + 2.0, y), egui::pos2(right - 2.0, y)],
            egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(218, 190, 150)),
        );

        // 木纹装饰
        for i in 0..3 {
            let grain_y = y + (4.0 + i as f32 * 1.7) * zoom;

            painter.line_segment(
                [
                    egui::pos2(left + 4.0, grain_y),
                    egui::pos2(right - 4.0, grain_y),
                ],
                egui::Stroke::new(0.6_f32, egui::Color32::from_white_alpha(22)),
            );
        }
    }

    // ========================================
    // 绘制仿实体精装书脊
    // ========================================

    fn draw_realistic_book(
        painter: &egui::Painter,
        book: &Book,
        rect: egui::Rect,
        zoom: f32,
        hovered: bool,
    ) {
        let color = Self::book_color(book);

        let gold = egui::Color32::from_rgb(220, 197, 148);

        let title_color = egui::Color32::from_rgb(250, 239, 215);

        let radius = (3.0 * zoom).round().clamp(1.0, 8.0) as u8;

        // ====================================
        // 1. 书籍投影
        // ====================================

        painter.rect_filled(
            rect.translate(egui::vec2(3.0 * zoom, 3.0 * zoom)),
            radius,
            egui::Color32::from_black_alpha(if hovered { 105 } else { 65 }),
        );

        // ====================================
        // 2. 书脊主体
        // ====================================

        painter.rect_filled(rect, radius, color);

        // ====================================
        // 3. 左侧暗部
        // ====================================

        let left_shadow = egui::Rect::from_min_max(
            rect.min,
            egui::pos2(rect.left() + 4.0 * zoom, rect.bottom()),
        );

        painter.rect_filled(left_shadow, 1, egui::Color32::from_black_alpha(45));

        // ====================================
        // 4. 书脊高光
        // ====================================

        let highlight_rect = egui::Rect::from_min_max(
            egui::pos2(rect.left() + 5.0 * zoom, rect.top() + 3.0 * zoom),
            egui::pos2(rect.left() + 7.0 * zoom, rect.bottom() - 3.0 * zoom),
        );

        painter.rect_filled(highlight_rect, 1, egui::Color32::from_white_alpha(32));

        // ====================================
        // 5. 右侧暗部
        // ====================================

        let right_shadow =
            egui::Rect::from_min_max(egui::pos2(rect.right() - 3.0 * zoom, rect.top()), rect.max);

        painter.rect_filled(right_shadow, 1, egui::Color32::from_black_alpha(40));

        // ====================================
        // 6. 书脊外边框
        // ====================================

        painter.rect_stroke(
            rect,
            radius,
            egui::Stroke::new(
                if hovered { 1.8 } else { 0.7_f32 },
                if hovered {
                    gold
                } else {
                    egui::Color32::from_black_alpha(100)
                },
            ),
            egui::StrokeKind::Inside,
        );

        // ====================================
        // 7. 烫金内边框
        // ====================================

        let inner_rect = rect.shrink(5.0 * zoom);

        painter.rect_stroke(
            inner_rect,
            2,
            egui::Stroke::new(0.7 * zoom, gold.gamma_multiply(0.65)),
            egui::StrokeKind::Inside,
        );

        // ====================================
        // 8. 顶部与底部装饰线
        // ====================================

        for offset in [12.0, 16.0] {
            let top_y = rect.top() + offset * zoom;

            let bottom_y = rect.bottom() - offset * zoom;

            for y in [top_y, bottom_y] {
                painter.line_segment(
                    [
                        egui::pos2(rect.left() + 7.0 * zoom, y),
                        egui::pos2(rect.right() - 7.0 * zoom, y),
                    ],
                    egui::Stroke::new(0.8 * zoom, gold.gamma_multiply(0.8)),
                );
            }
        }

        // ====================================
        // 9. 底部菱形装饰
        // ====================================

        let diamond_center = egui::pos2(rect.center().x, rect.bottom() - 8.5 * zoom);

        let diamond_size = 2.2 * zoom;

        painter.add(egui::Shape::convex_polygon(
            vec![
                diamond_center + egui::vec2(0.0, -diamond_size),
                diamond_center + egui::vec2(diamond_size, 0.0),
                diamond_center + egui::vec2(0.0, diamond_size),
                diamond_center + egui::vec2(-diamond_size, 0.0),
            ],
            gold,
            egui::Stroke::NONE,
        ));

        // ====================================
        // 10. 竖排书名
        // ====================================

        let font_size = 12.0 * zoom;

        let line_height = 13.5 * zoom;

        let text_height = (rect.height() - 44.0 * zoom).max(line_height);

        let max_chars = (text_height / line_height).floor().max(1.0) as usize;

        let mut chars: Vec<char> = book.title.chars().collect();

        // 长书名自动省略
        if chars.len() > max_chars {
            chars.truncate(max_chars.saturating_sub(1));

            chars.push('…');
        }

        let total_height = chars.len() as f32 * line_height;

        let start_y = rect.center().y - total_height * 0.5;

        for (index, ch) in chars.into_iter().enumerate() {
            let position = egui::pos2(rect.center().x, start_y + index as f32 * line_height);

            painter.text(
                position,
                egui::Align2::CENTER_TOP,
                ch.to_string(),
                egui::FontId::proportional(font_size),
                title_color,
            );
        }
    }

    // ========================================
    // 根据书籍生成稳定的哈希值
    // ========================================

    fn book_hash(book: &Book) -> u64 {
        let mut hash = 0xcbf29ce484222325_u64;

        for byte in book
            .title
            .bytes()
            .chain(std::iter::once(0))
            .chain(book.author.bytes())
        {
            hash ^= byte as u64;

            hash = hash.wrapping_mul(0x100000001b3);
        }

        hash
    }

    // ========================================
    // 自动生成书籍颜色
    // ========================================

    fn book_color(book: &Book) -> egui::Color32 {
        let index = (Self::book_hash(book) % BOOK_COLORS.len() as u64) as usize;

        let [r, g, b] = BOOK_COLORS[index];

        egui::Color32::from_rgb(r, g, b)
    }

    // ========================================
    // 自动生成书籍尺寸
    // ========================================

    fn book_dimensions(book: &Book, zoom: f32) -> (f32, f32) {
        let hash = Self::book_hash(book);

        // 书籍宽度：38 ~ 56
        let width = BOOK_MIN_WIDTH + ((hash >> 8) % 19) as f32;

        // 书籍高度：100 ~ 135
        let height = BOOK_MIN_HEIGHT + ((hash >> 16) % 36) as f32;

        (width * zoom, height * zoom)
    }
}
