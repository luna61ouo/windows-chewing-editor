// SPDX-License-Identifier: GPL-3.0-or-later

//! The English word list. The rules live in `chewing_tip_core::english_words`, shared with
//! the input method.

use std::fs;

use anyhow::{Context, Result, bail};
use chewing_tip_core::config::Config;
use chewing_tip_core::english_words;
use chewing_tip_core::sync::saved_something;

#[tauri::command]
pub(super) fn load_english_words() -> String {
    english_words::normalize(&Config::load_english_words())
}

/// Returns what was really written.
#[tauri::command]
pub(super) fn save_english_words(text: String) -> Result<String, String> {
    let saved = Config::save_english_words(&text).map_err(|e| format!("無法儲存英文字庫：{e}"))?;
    saved_something();
    Ok(saved)
}

#[tauri::command]
pub(super) fn merge_english_words(current: String, incoming: String) -> String {
    english_words::merge(&current, &incoming)
}

#[tauri::command]
pub(super) fn read_english_words(path: String) -> Result<String, String> {
    read_text(&path).map_err(|e| format!("{e:#}"))
}

#[tauri::command]
pub(super) fn export_english_words(path: String, text: String) -> Result<(), String> {
    fs::write(path, english_words::normalize(&text))
        .context("無法寫入檔案")
        .map_err(|e| format!("{e:#}"))
}

/// A word list picked by the user, in any of the encodings Windows programs write.
pub(super) fn read_text(path: &str) -> Result<String> {
    const MAX_BYTES: u64 = 16 * 1024 * 1024;
    let size = fs::metadata(path).context("無法讀取檔案")?.len();
    if size > MAX_BYTES {
        bail!("檔案太大，不像是字庫");
    }
    Ok(english_words::decode(
        &fs::read(path).context("無法讀取檔案")?,
    ))
}
