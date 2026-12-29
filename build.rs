fn main() {
    // 仅在 Windows 平台下为 exe 绑定图标
    if std::env::var("CARGO_CFG_TARGET_OS").unwrap() == "windows" {
        let mut res = winres::WindowsResource::new();
        // 指定你的图标文件路径（请准备一个 BookTree.ico 放在项目根目录下）
        res.set_icon("BookTree.ico");
        if let Err(e) = res.compile() {
            eprintln!("{}", e);
            std::process::exit(1);
        }
    }
}
