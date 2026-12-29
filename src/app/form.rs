use super::BookTrackerApp;
use crate::model::Book;
use eframe::egui;

// ================================
// 添加书籍表单样式参数
// ================================

// 输入框高度
const INPUT_HEIGHT: f32 = 32.0;

// 输入框圆角
const INPUT_RADIUS: u8 = 6;

// 标签宽度
const LABEL_WIDTH: f32 = 76.0;

// 输入框默认不透明度
const INPUT_ALPHA: u8 = 140;

// 鼠标悬停时的不透明度
const HOVER_ALPHA: u8 = 166;

// 输入框激活时的不透明度
const FOCUS_ALPHA: u8 = 204;

// 表单背景不透明度
const PANEL_ALPHA: u8 = 60;

impl BookTrackerApp {
    // ================================
    // 绘制添加书籍板块
    // ================================

    pub(super) fn draw_book_form(&mut self, ui: &mut egui::Ui) {
        let theme_color = self.theme_color();

        // 获取用户设置的输入框背景颜色
        let input_color = self.config.input_color;

        let panel_color = egui::Color32::from_rgba_unmultiplied(12, 18, 16, PANEL_ALPHA);

        // 半透明表单容器
        egui::Frame::new()
            .fill(panel_color)
            .corner_radius(12)
            .inner_margin(12)
            .stroke(egui::Stroke::new(1.0_f32, egui::Color32::from_white_alpha(35)))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());

                // 局部文字颜色
                // 保证复杂背景下的可读性
                ui.visuals_mut().override_text_color = Some(egui::Color32::from_rgb(240, 244, 242));

                // 调整表单控件之间的距离
                ui.spacing_mut().item_spacing = egui::vec2(10.0, 8.0);

                // 板块标题
                ui.label(egui::RichText::new("添加书籍").size(20.0).strong());

                ui.add_space(4.0);

                // 书名
                Self::draw_input_row(
                    ui,
                    "书名",
                    "请输入书名",
                    &mut self.draft.title,
                    input_color,
                    theme_color,
                );

                // 作者
                Self::draw_input_row(
                    ui,
                    "作者",
                    "请输入作者",
                    &mut self.draft.author,
                    input_color,
                    theme_color,
                );

                // 阅读日期
                Self::draw_input_row(
                    ui,
                    "阅读日期",
                    "例如 2026-12-27",
                    &mut self.draft.read_date,
                    input_color,
                    theme_color,
                );

                // 书籍类型
                Self::draw_input_row(
                    ui,
                    "书籍类型",
                    "例如 小说、历史",
                    &mut self.draft.category,
                    input_color,
                    theme_color,
                );

                ui.add_space(4.0);

                // 添加按钮
                ui.horizontal(|ui| {
                    // 与输入框左侧对齐
                    ui.add_space(LABEL_WIDTH + ui.spacing().item_spacing.x);

                    // 根据主题颜色计算按钮文字颜色
                    let button_text_color = Self::contrast_text_color(theme_color);

                    let button = egui::Button::new(
                        egui::RichText::new("＋ 添加到清单")
                            .size(14.0)
                            .strong()
                            .color(button_text_color),
                    )
                    .fill(theme_color)
                    .corner_radius(INPUT_RADIUS)
                    .stroke(egui::Stroke::NONE);

                    let button_width = ui.available_width().max(40.0);

                    if ui.add_sized([button_width, 34.0], button).clicked() {
                        self.add_book();
                    }
                });

                // 状态提示
                if !self.message.is_empty() {
                    ui.add_space(2.0);

                    ui.label(egui::RichText::new(&self.message).size(13.0));
                }
            });
    }

    // ================================
    // 绘制单行表单
    // ================================

    fn draw_input_row(
        ui: &mut egui::Ui,
        label: &str,
        hint: &str,
        value: &mut String,
        input_color: [u8; 3],
        theme_color: egui::Color32,
    ) {
        ui.horizontal(|ui| {
            // 固定标签宽度
            // 使所有输入框保持对齐
            ui.add_sized(
                [LABEL_WIDTH, INPUT_HEIGHT],
                egui::Label::new(egui::RichText::new(label).size(14.0)),
            );

            // 绘制玻璃风格输入框
            Self::glass_text_edit(ui, value, hint, input_color, theme_color);
        });
    }

    // ================================
    // 半透明玻璃风格输入框
    // ================================

    fn glass_text_edit(
        ui: &mut egui::Ui,
        value: &mut String,
        hint: &str,
        input_color: [u8; 3],
        theme_color: egui::Color32,
    ) -> egui::Response {
        let [r, g, b] = input_color;

        // 预留背景与边框绘制位置
        // 确保背景位于输入文字下方
        let background_shape = ui.painter().add(egui::Shape::Noop);

        let border_shape = ui.painter().add(egui::Shape::Noop);

        // 输入框自适应剩余宽度
        let width = ui.available_width().max(40.0);

        // 创建无默认背景的输入框
        let response = ui.add_sized(
            [width, INPUT_HEIGHT],
            egui::TextEdit::singleline(value)
                .hint_text(egui::RichText::new(hint).color(egui::Color32::from_rgb(185, 200, 192)))
                .font(egui::FontId::proportional(14.0))
                .text_color(egui::Color32::WHITE)
                .margin(egui::Margin::symmetric(10, 6))
                .desired_width(width)
                .frame(false),
        );

        // 根据交互状态设置透明度与边框
        let (alpha, border_color, border_width) = if response.has_focus() {
            // 正在输入
            (FOCUS_ALPHA, theme_color, 1.5)
        } else if response.hovered() {
            // 鼠标悬停
            (HOVER_ALPHA, egui::Color32::from_white_alpha(150), 1.0)
        } else {
            // 默认状态
            (INPUT_ALPHA, egui::Color32::from_white_alpha(85), 1.0_f32)
        };

        // 使用用户自定义的输入框颜色
        // 并添加透明度
        let fill_color = egui::Color32::from_rgba_unmultiplied(r, g, b, alpha);

        // 绘制半透明背景
        ui.painter().set(
            background_shape,
            egui::Shape::rect_filled(response.rect, INPUT_RADIUS, fill_color),
        );

        // 绘制圆角边框
        ui.painter().set(
            border_shape,
            egui::Shape::rect_stroke(
                response.rect,
                INPUT_RADIUS,
                egui::Stroke::new(border_width, border_color),
                egui::StrokeKind::Inside,
            ),
        );

        response
    }

    // ================================
    // 自动计算按钮文字颜色
    // ================================

    fn contrast_text_color(color: egui::Color32) -> egui::Color32 {
        let to_linear = |value: u8| {
            let value = value as f32 / 255.0;

            if value <= 0.04045 {
                value / 12.92
            } else {
                ((value + 0.055) / 1.055).powf(2.4)
            }
        };

        let luminance = 0.2126 * to_linear(color.r())
            + 0.7152 * to_linear(color.g())
            + 0.0722 * to_linear(color.b());

        if luminance > 0.179 {
            egui::Color32::BLACK
        } else {
            egui::Color32::WHITE
        }
    }

    // ================================
    // 添加书籍业务逻辑
    // ================================

    fn add_book(&mut self) {
        let book = Book {
            title: self.draft.title.trim().to_owned(),

            author: self.draft.author.trim().to_owned(),

            read_date: self.draft.read_date.trim().to_owned(),

            category: self.draft.category.trim().to_owned(),
        };

        // 检查书名
        if book.title.is_empty() {
            self.message = "请先填写书名。".to_owned();

            return;
        }

        // 检查书籍类型
        if book.category.is_empty() {
            self.message = "请填写书籍类型。".to_owned();

            return;
        }

        // 添加书籍
        self.books.push(book);

        match self.save_books() {
            Ok(()) => {
                self.draft = Book::default();

                self.message = "书籍已添加。".to_owned();
            }

            Err(error) => {
                // 保存失败时回滚
                self.books.pop();

                self.message = format!("添加失败：{error}");
            }
        }
    }
}
