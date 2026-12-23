// SPDX-License-Identifier: GPL-3.0-or-later

//! The user's own Chinese words: libchewing's user_dict.csv, one `word,bopomofo,boost` a line.

use std::fs;
use std::io::ErrorKind;
use std::path::PathBuf;

use anyhow::{Context, Result};
use chewing::SearchPath;
use chewing_tip_core::sync::saved_something;

use crate::library::{Entry, parse_chinese, render_chinese};

fn user_dict_path() -> Result<PathBuf> {
    SearchPath::from_env()
        .user_file_path("user_dict.csv")
        .context("找不到使用者資料夾")
}

pub(super) fn load() -> Result<Vec<Entry>> {
    match fs::read_to_string(user_dict_path()?) {
        Ok(text) => Ok(parse_chinese(text.trim_start_matches('\u{feff}'))),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(vec![]),
        Err(e) => Err(e).context("無法讀取中文詞庫"),
    }
}

pub(super) fn save(entries: &[Entry]) -> Result<()> {
    let content = render_chinese(entries)?;
    let path = user_dict_path()?;
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir).context("無法建立使用者資料夾")?;
    }
    // Never leave a half-written file: the input method may read it at any time.
    let temp = path.with_extension("csv.new");
    fs::write(&temp, content).context("無法寫入中文詞庫")?;
    fs::rename(&temp, &path).context("無法寫入中文詞庫")
}

#[tauri::command]
pub(super) fn load_user_words() -> Result<Vec<Entry>, String> {
    load().map_err(|e| format!("{e:#}"))
}

#[tauri::command]
pub(super) fn save_user_words(entries: Vec<Entry>) -> Result<(), String> {
    save(&entries).map_err(|e| format!("{e:#}"))?;
    saved_something();
    Ok(())
}
