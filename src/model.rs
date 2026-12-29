use serde::{Deserialize, Serialize};

// 书籍数据模型
#[derive(Debug, Default, Clone, Serialize, Deserialize)]
pub(crate) struct Book {
    pub(crate) title: String,
    pub(crate) author: String,
    pub(crate) read_date: String,
    pub(crate) category: String,
}

// 用户配置模型
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct UserConfig {
    pub(crate) username: String,

    pub(crate) theme_color: [u8; 3],
    pub(crate) text_color: [u8; 3],
    pub(crate) input_color: [u8; 3],

    pub(crate) background_path: Option<String>,
    pub(crate) background_opacity: f32,

    pub(crate) avatar_path: Option<String>,
}

// 默认用户配置
impl Default for UserConfig {
    fn default() -> Self {
        Self {
            username: "我的书架".to_owned(),

            theme_color: [80, 140, 210],
            text_color: [240, 240, 240],
            input_color: [28, 28, 28],

            background_path: None,
            background_opacity: 0.35,

            avatar_path: None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn load_legacy_config() {
        let json = r#"{"username":"读者"}"#;

        let config: UserConfig = serde_json::from_str(json).unwrap();

        assert_eq!(config.username, "读者");
        assert_eq!(config.theme_color, [80, 140, 210]);
        assert_eq!(config.avatar_path, None);
    }
}
