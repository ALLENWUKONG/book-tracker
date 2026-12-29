mod appearance;
mod form;
mod list;
mod shelf;
mod textures;
mod toolbar;

use crate::model::{Book, UserConfig};
use crate::storage;

use eframe::egui;
use std::io;

pub(crate) struct BookTrackerApp {
    // 书籍数据
    books: Vec<Book>,

    // 当前正在输入的书籍
    draft: Book,

    // 用户配置
    config: UserConfig,

    // 分类与检索
    selected_category: String,
    search_query: String,

    // 状态消息
    message: String,

    // 图片纹理
    background_texture: Option<egui::TextureHandle>,
    avatar_texture: Option<egui::TextureHandle>,

    // 书架视图状态
    show_shelf: bool,
    shelf_zoom: f32,
    shelf_pan: egui::Vec2,
}

impl BookTrackerApp {
    // 初始化应用
    pub(crate) fn new(context: &egui::Context) -> io::Result<Self> {
        let books: Vec<Book> = storage::load(storage::BOOKS_PATH)?;

        let config: UserConfig = storage::load(storage::CONFIG_PATH)?;

        let background_texture = config
            .background_path
            .as_deref()
            .and_then(|path| Self::load_background_texture(context, path));

        let avatar_texture = config
            .avatar_path
            .as_deref()
            .and_then(|path| Self::load_avatar_texture(context, path));

        Ok(Self {
            books,
            draft: Book::default(),
            config,

            selected_category: String::new(),
            search_query: String::new(),

            message: String::new(),

            background_texture,
            avatar_texture,

            show_shelf: true,
            shelf_zoom: 1.0,
            shelf_pan: egui::Vec2::ZERO,
        })
    }

    // 保存书籍
    fn save_books(&self) -> io::Result<()> {
        storage::save(storage::BOOKS_PATH, &self.books)
    }

    // 保存用户配置
    fn save_config(&mut self) {
        if let Err(error) = storage::save(storage::CONFIG_PATH, &self.config) {
            self.message = format!("配置保存失败：{error}");
        }
    }

    // 获取主题颜色
    fn theme_color(&self) -> egui::Color32 {
        let [r, g, b] = self.config.theme_color;

        egui::Color32::from_rgb(r, g, b)
    }
}

// ========================================
// 应用主界面
// ========================================

impl eframe::App for BookTrackerApp {
    fn update(&mut self, context: &egui::Context, _frame: &mut eframe::Frame) {
        self.apply_style(context);

        egui::CentralPanel::default().show(context, |ui| {
            // ============================
            // 第一层：固定背景图片
            // ============================

            self.draw_background(ui);

            // ============================
            // 第二层：固定顶部用户信息
            // ============================

            // 限制顶部区域高度，避免展开外观设置后
            // 完全占用小窗口的显示空间
            let header_max_height = (ui.available_height() * 0.45).max(1.0);

            egui::ScrollArea::vertical()
                .id_salt("appearance_scroll")
                .max_height(header_max_height)
                .auto_shrink([false, true])
                .show(ui, |ui| {
                    self.draw_appearance(ui, context);
                });

            ui.separator();

            // ============================
            // 第三层：统一内容滚动区域
            // ============================

            egui::ScrollArea::vertical()
                .id_salt("main_content_scroll")
                .auto_shrink([false, false])
                .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysVisible)
                .drag_to_scroll(false)
                .show(ui, |ui| {
                    // 添加书籍板块
                    self.draw_book_form(ui);

                    ui.add_space(8.0);
                    ui.separator();
                    ui.add_space(4.0);

                    // 功能工具栏
                    self.draw_toolbar(ui);

                    ui.add_space(4.0);
                    ui.separator();
                    ui.add_space(4.0);

                    // 书架与列表视图
                    if self.show_shelf {
                        self.draw_shelf_view(ui, context);
                    } else {
                        self.draw_list_view(ui);
                    }

                    // 底部留白
                    ui.add_space(16.0);
                });
        });
    }
}
