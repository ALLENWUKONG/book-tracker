
<div align="center">

# 📚 BookTree - 书屿

**让每一本读过的书，都在属于你的书架上留下痕迹。**

A lightweight personal library and reading tracker built with Rust.

[![Release](https://img.shields.io/github/v/release/ALLENWUKONG/book-tracker?style=flat-square&color=2ea44f)](https://github.com/ALLENWUKONG/book-tracker/releases)
[![License](https://img.shields.io/github/license/ALLENWUKONG/book-tracker?style=flat-square)](LICENSE)
![Platform](https://img.shields.io/badge/Platform-Windows%20x64-0078D6?style=flat-square&logo=windows)
![Rust](https://img.shields.io/badge/Rust-2024-DEA584?style=flat-square&logo=rust)
[![Downloads](https://img.shields.io/github/downloads/ALLENWUKONG/book-tracker/total?style=flat-square&color=blue)](https://github.com/ALLENWUKONG/book-tracker/releases)
[![Stars](https://img.shields.io/github/stars/ALLENWUKONG/book-tracker?style=flat-square&color=yellow)](https://github.com/ALLENWUKONG/book-tracker/stargazers)
[![Issues](https://img.shields.io/github/issues/ALLENWUKONG/book-tracker?style=flat-square)](https://github.com/ALLENWUKONG/book-tracker/issues)

[![Download](https://img.shields.io/badge/Download-Windows%20x64-2ea44f?style=for-the-badge&logo=github)](https://github.com/ALLENWUKONG/book-tracker/releases/latest)

[项目简介](#项目简介--introduction) ·
[主要功能](#主要功能--features) ·
[软件下载](#软件下载--download) ·
[源代码编译](#源代码编译--build-from-source) ·
[问题反馈](#问题反馈--feedback)

</div>

---

## 项目简介 | Introduction

**BookTree - 书屿** 是一款使用 Rust 和 egui/eframe 开发的轻量化个人书籍管理与阅读记录桌面应用程序。

它将传统的书籍清单与可视化书架相结合，帮助用户记录阅读经历、整理个人藏书，并通过个性化设置打造属于自己的数字书房。

无需注册账号，书籍记录和个性化配置保存在本地。

BookTree is a lightweight desktop application designed to help users organize their personal libraries, track reading records, and create a personalized visual bookshelf.

## 设计理念 | Design Philosophy

- **轻量化**：简洁的桌面应用，减少不必要的使用负担。
- **可视化**：让阅读记录不再只是冷冰冰的文字列表。
- **个性化**：打造具有个人风格的专属数字书架。
- **本地化**：个人数据保存在本地，由用户自行管理。
- **开源化**：开放源代码，欢迎学习、交流和共同开发。

## 主要功能 | Features

| 功能 | 功能说明 |
|------|----------|
| 📚 书籍管理 | 添加和管理个人书籍信息 |
| 📖 可视化书架 | 以书架形式直观展示个人藏书 |
| 📋 列表视图 | 通过列表查看和管理阅读记录 |
| 🏷️ 书籍分类 | 根据不同书籍类型整理个人藏书 |
| 📅 阅读记录 | 记录书名、作者及阅读日期 |
| 🔍 书架缩放 | 支持书架缩放和视图重置 |
| 👤 自定义头像 | 设置个人书架名称及头像 |
| 🖼️ 自定义背景 | 使用个人喜欢的图片作为背景 |
| 🎨 外观设置 | 自定义软件界面外观 |
| 📝 Markdown 导出 | 将阅读记录导出为 Markdown 文档 |
| 💾 本地存储 | 使用 JSON 文件保存书籍及配置 |
| 📦 便携运行 | 下载解压即可运行，无需安装 Rust |


## 软件界面 | Screenshots

### 🏠 软件主界面 | Main Interface

<div align="center">
  <img src="screenshots/main.png" width="90%" alt="BookTree 软件主界面">
  <p><em>简洁直观的书籍录入与个人书架管理界面</em></p>
</div>

### 📚 可视化书架 | Visual Bookshelf

<div align="center">
  <img src="screenshots/bookshelf.png" width="90%" alt="BookTree 可视化书架">
  <p><em>以可视化书架的形式展示个人藏书与阅读记录</em></p>
</div>

### 📋 书籍列表 | Book List

<div align="center">
  <img src="screenshots/list.png" width="90%" alt="BookTree 书籍列表">
  <p><em>集中查看和管理书名、作者、阅读日期及书籍分类</em></p>
</div>

### 🎨 个性化外观 | Appearance

<div align="center">
  <img src="screenshots/appearance.png" width="90%" alt="BookTree 个性化外观">
  <p><em>自定义头像、背景与界面外观，打造专属数字书房</em></p>
</div>

---


## 软件下载 | Download

<div align="center">

[![Download BookTree](https://img.shields.io/badge/下载最新版-Windows%20x64-2ea44f?style=for-the-badge&logo=github)](https://github.com/ALLENWUKONG/book-tracker/releases/latest)

</div>

### 系统支持 | System Requirements

| 项目 | 说明 |
|------|------|
| 操作系统 | Windows |
| 处理器架构 | x86_64（64 位） |
| 发行格式 | ZIP 压缩包 |
| 安装方式 | 绿色便携版 |
| Rust 开发环境 | 普通用户无需安装 |

### 首个公开版本 | Initial Release

| 版本 | 平台 | 压缩包大小 | 下载 |
|------|------|------------|------|
| v0.1.0 | Windows x64 | 约 5.02 MB | [立即下载](https://github.com/ALLENWUKONG/book-tracker/releases/download/v0.1.0/BookTree-v0.1.0-Windows-x64.zip) |

- [下载最新版本](https://github.com/ALLENWUKONG/book-tracker/releases/latest)
- [查看所有历史版本](https://github.com/ALLENWUKONG/book-tracker/releases)
- [查看 v0.1.0 发布说明](https://github.com/ALLENWUKONG/book-tracker/releases/tag/v0.1.0)

### 使用方法 | Installation

1. 进入 GitHub Releases 页面。
2. 下载对应的 Windows ZIP 软件压缩包。
3. 将压缩包完整解压至具有写入权限的文件夹。
4. 双击 `book_tree.exe` 启动程序。
5. 开始创建属于自己的个人书架。

建议不要直接在 ZIP 压缩包内部运行软件。

### 发行包结构 | Package Contents

```text
BookTree-v0.1.0-Windows-x64/
├── book_tree.exe
├── LICENSE
├── README.md
└── 使用说明.txt
```

## 数据存储 | Data Storage

BookTree 使用 JSON 文件进行本地数据存储。

软件会在使用过程中自动创建数据目录及相应的数据文件。

```text
BookTree/
├── book_tree.exe
└── data/
    ├── books.json
    └── config.json
```

| 文件 | 用途 |
|------|------|
| `books.json` | 保存个人书籍信息及阅读记录 |
| `config.json` | 保存用户名、头像、背景及个性化配置 |

### 数据备份 | Data Backup

在迁移、重新安装或升级软件之前，建议：

1. 关闭 BookTree 软件。
2. 备份整个 `data` 文件夹。
3. 同时备份软件配置中引用的外部图片资源。
4. 将备份保存至安全的位置。

请勿随意删除 `data` 文件夹，以免造成个人阅读记录丢失。

## 技术栈 | Technology Stack

| 技术 | 用途 |
|------|------|
| Rust | 核心程序开发语言 |
| Cargo | 项目构建与依赖管理 |
| egui / eframe | 桌面图形用户界面 |
| serde | 数据序列化与反序列化 |
| serde_json | JSON 数据处理 |
| fontdb | 系统字体查找与管理 |
| rfd | 原生文件选择对话框 |
| image | 图片加载与处理 |
| winres | Windows 可执行程序资源嵌入 |

项目使用 Rust Edition 2024。

## 项目结构 | Project Structure

```text
book-tracker/
├── src/
│   ├── app/
│   │   ├── appearance.rs
│   │   ├── form.rs
│   │   ├── list.rs
│   │   ├── shelf.rs
│   │   ├── textures.rs
│   │   └── toolbar.rs
│   ├── app.rs
│   ├── main.rs
│   ├── markdown.rs
│   ├── model.rs
│   └── storage.rs
├── BookTree.ico
├── build.rs
├── Cargo.toml
├── Cargo.lock
├── .gitignore
├── LICENSE
└── README.md
```

### 核心模块 | Core Modules

| 模块 | 主要职责 |
|------|----------|
| `main.rs` | 程序入口 |
| `app.rs` | 应用程序状态与界面组织 |
| `appearance.rs` | 个性化外观设置 |
| `form.rs` | 书籍信息录入界面 |
| `list.rs` | 书籍列表视图 |
| `shelf.rs` | 可视化书架 |
| `textures.rs` | 图片及纹理资源处理 |
| `toolbar.rs` | 工具栏界面 |
| `markdown.rs` | Markdown 文档导出 |
| `model.rs` | 数据模型定义 |
| `storage.rs` | 本地数据存储 |

## 源代码编译 | Build from Source

### 开发环境 | Prerequisites

请提前安装：

- [Rust](https://www.rust-lang.org/tools/install)
- [Git](https://git-scm.com/)
- Windows MSVC C++ 构建工具

推荐使用 Visual Studio Code 进行开发。

### 1. 克隆项目

```bash
git clone https://github.com/ALLENWUKONG/book-tracker.git
```

### 2. 进入项目目录

```bash
cd book-tracker
```

### 3. 运行开发版本

```bash
cargo run --locked
```

### 4. 编译正式版本

```bash
cargo build --release --locked
```

### 5. 运行编译后的程序

Windows 平台的可执行文件默认位于：

```text
target/release/book_tree.exe
```

在 Windows PowerShell 中执行：

```powershell
.\target\release\book_tree.exe
```

## 版本历史 | Changelog

### v0.1.0

首个公开开源版本。

- 实现个人书籍信息管理。
- 支持可视化书架与列表视图。
- 支持书籍类型分类。
- 支持自定义书架名称、头像和背景。
- 支持个性化外观配置。
- 支持 Markdown 导出。
- 支持 JSON 本地数据保存。
- 修复 Rust 浮点类型兼容性警告。
- 发布 Windows x64 便携发行包。
- 通过本机独立运行、数据保存及下载运行验证。

完整更新记录请访问：

[GitHub Releases](https://github.com/ALLENWUKONG/book-tracker/releases)

## 兼容性 | Compatibility

目前项目提供 Windows x64 版本。

已经完成本机环境下的独立启动、书籍添加、数据保存、配置恢复及 GitHub 下载运行测试。

由于项目仍处于早期开发阶段，尚未进行广泛的跨设备兼容性测试。

目前未提供 Linux、macOS 和 Windows ARM64 的预编译发行包。

欢迎用户反馈不同设备和系统环境下的使用情况。

## 未来规划 | Roadmap

以下为候选开发方向，具体功能将根据实际需求与项目进展进行调整。

- [x] 基础书籍管理
- [x] 可视化书架
- [x] 书籍分类管理
- [x] 列表视图
- [x] 个性化外观配置
- [x] Markdown 导出
- [x] 本地 JSON 数据存储
- [x] Windows x64 软件发行
- [ ] 完善书籍搜索与筛选体验
- [ ] 优化书架布局及交互体验
- [ ] 完善数据导入与备份功能
- [ ] 增加阅读统计与可视化分析
- [ ] 完善多语言支持
- [ ] 探索更多操作系统的兼容性

## 问题反馈 | Feedback

如果你在使用 BookTree 的过程中遇到问题，或者有新的功能建议，欢迎通过 GitHub Issues 与我交流。

[提交 Bug 或功能建议](https://github.com/ALLENWUKONG/book-tracker/issues/new)

提交问题时，建议提供以下信息：

- 软件版本
- 操作系统版本
- 问题描述
- 问题复现步骤
- 相关错误提示或截图

请勿在公开 Issue 中上传含有私人阅读记录或其他敏感信息的数据文件。

## 参与贡献 | Contributing

欢迎对本项目感兴趣的开发者参与贡献。

你可以通过以下方式帮助 BookTree 成长：

- 提交 Bug 报告。
- 提出功能建议。
- 改进项目文档。
- 优化代码实现。
- 完善软件界面。
- 参与兼容性测试。
- 提交 Pull Request。

### 贡献流程

1. Fork 本项目。
2. 创建新的开发分支。
3. 完成代码修改与测试。
4. 提交修改记录。
5. 创建 Pull Request。

感谢每一位参与项目建设的开发者和用户。

## 开源协议 | License

本项目采用 [MIT License](LICENSE) 开源协议。

在遵守许可证相关条件的前提下，你可以自由使用、学习、修改及分发本项目。

第三方依赖库和相关素材遵循各自的许可证。

Copyright (c) 2026 ALLENWUKONG

## 开发者 | Author

**ALLENWUKONG（小胖爱吃鸡蛋饼）**

- GitHub：[ALLENWUKONG](https://github.com/ALLENWUKONG)
- Project：[BookTree - 书屿](https://github.com/ALLENWUKONG/book-tracker)
- Releases：[软件下载](https://github.com/ALLENWUKONG/book-tracker/releases)
- Issues：[问题反馈](https://github.com/ALLENWUKONG/book-tracker/issues)

---

<div align="center">

### ⭐ Star History

[![Star History Chart](https://api.star-history.com/svg?repos=ALLENWUKONG/book-tracker&type=Date)](https://star-history.com/#ALLENWUKONG/book-tracker&Date)

---

**如果 BookTree 对你有所帮助，欢迎为项目点亮 Star！**

If you find BookTree useful, please consider giving it a star!

📚 **BookTree - 书屿**

让阅读有迹可循，让书籍拥有归处。

Made with ❤️ and Rust by ALLENWUKONG.

</div>
