use serde::{Serialize, de::DeserializeOwned};
use std::fs;
use std::io;
use std::path::Path;

pub(crate) const BOOKS_PATH: &str = "data/books.json";
pub(crate) const CONFIG_PATH: &str = "data/config.json";

// 通用 JSON 读取
pub(crate) fn load<T>(path: impl AsRef<Path>) -> io::Result<T>
where
    T: DeserializeOwned + Default,
{
    let path = path.as_ref();

    match fs::read_to_string(path) {
        Ok(text) => serde_json::from_str(&text).map_err(|error| {
            io::Error::new(
                io::ErrorKind::InvalidData,
                format!("无法解析 {}：{}", path.display(), error),
            )
        }),

        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(T::default()),

        Err(error) => Err(io::Error::new(
            error.kind(),
            format!("无法读取 {}：{}", path.display(), error),
        )),
    }
}

// 通用 JSON 保存
pub(crate) fn save<T>(path: impl AsRef<Path>, value: &T) -> io::Result<()>
where
    T: Serialize + ?Sized,
{
    let path = path.as_ref();

    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }

    let json = serde_json::to_vec_pretty(value).map_err(io::Error::other)?;

    // 先写入临时文件，降低原文件损坏风险
    let temp_path = path.with_extension("json.tmp");

    fs::write(&temp_path, json)?;

    fs::rename(&temp_path, path)?;

    Ok(())
}
