// SPDX-License-Identifier: GPL-3.0-or-later

//! The user's own Chinese words: libchewing's user_dict.csv, one `word,bopomofo,boost` a line.

use std::fs;
use std::io::ErrorKind;
use std::path::PathBuf;

use anyhow::{Context, Result, bail};
use chewing::SearchPath;
use chewing::user::UserDict;
use chewing::zhuyin::SyllableVec;
use chewing_tip_core::sync::saved_something;
use serde::{Deserialize, Serialize};

use crate::english::read_text;

#[derive(Debug, PartialEq, Deserialize, Serialize)]
pub(super) struct Entry {
    word: String,
    bopomofo: String,
    boost: i8,
}

fn parse(text: &str) -> Vec<Entry> {
    text.lines()
        .filter_map(|line| {
            let mut parts = line.split(',').map(str::trim);
            let word = parts.next()?.to_string();
            let bopomofo = parts
                .next()?
                // number one vs. bopomofo I
                .replace('一', "ㄧ")
                .split_whitespace()
                .collect::<Vec<_>>()
                .join(" ");
            let boost = parts
                .next()
                .and_then(|b| b.parse::<i8>().ok())
                .unwrap_or(0)
                .clamp(UserDict::MIN, UserDict::MAX);
            let usable =
                !word.is_empty() && !bopomofo.is_empty() && bopomofo.parse::<SyllableVec>().is_ok();
            usable.then_some(Entry {
                word,
                bopomofo,
                boost,
            })
        })
        .collect()
}

fn render(entries: &[Entry]) -> Result<String> {
    let mut out = String::new();
    for Entry {
        word,
        bopomofo,
        boost,
    } in entries
    {
        if word.is_empty() || word.contains([',', '\n', '\r']) {
            bail!("「{word}」不能存進詞庫：不能是空白、不能有逗號");
        }
        bopomofo
            .parse::<SyllableVec>()
            .with_context(|| format!("「{word}」的注音 {bopomofo} 不正確"))?;
        out.push_str(&format!("{word},{bopomofo},{boost}\n"));
    }
    Ok(out)
}

fn user_dict_path() -> Result<PathBuf> {
    SearchPath::from_env()
        .user_file_path("user_dict.csv")
        .context("找不到使用者資料夾")
}

fn load() -> Result<Vec<Entry>> {
    match fs::read_to_string(user_dict_path()?) {
        Ok(text) => Ok(parse(text.trim_start_matches('\u{feff}'))),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(vec![]),
        Err(e) => Err(e).context("無法讀取中文詞庫"),
    }
}

fn save(entries: &[Entry]) -> Result<()> {
    let content = render(entries)?;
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

/// Reads a file to import. Nothing is written; the window merges and saves.
#[tauri::command]
pub(super) fn read_user_words(path: String) -> Result<Vec<Entry>, String> {
    fn inner(path: &str) -> Result<Vec<Entry>> {
        let entries = parse(&read_text(path)?);
        if entries.is_empty() {
            bail!("檔案裡沒有可以用的詞。每一行要是：詞,注音（注音之間用空格隔開）");
        }
        Ok(entries)
    }
    inner(&path).map_err(|e| format!("{e:#}"))
}

#[tauri::command]
pub(super) fn export_user_words(path: String, entries: Vec<Entry>) -> Result<(), String> {
    fn inner(path: &str, entries: &[Entry]) -> Result<()> {
        // Excel only recognizes UTF-8 with the mark in front.
        fs::write(path, format!("\u{feff}{}", render(entries)?)).context("無法寫入檔案")
    }
    inner(&path, &entries).map_err(|e| format!("{e:#}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(word: &str, bopomofo: &str, boost: i8) -> Entry {
        Entry {
            word: word.into(),
            bopomofo: bopomofo.into(),
            boost,
        }
    }

    #[test]
    fn round_trip() {
        let entries = vec![entry("露娜", "ㄌㄨˋ ㄋㄚˋ", 0), entry("泡殼", "ㄆㄠˋ ㄎㄜˊ", -100)];
        assert_eq!(parse(&render(&entries).unwrap()), entries);
    }

    #[test]
    fn unusable_lines_are_skipped() {
        let text = "露娜, ㄌㄨˋ  ㄋㄚˋ\r\n\r\n沒有注音\n錯的,abc,0\n一下,一ˊ ㄒ一ㄚˋ,300\n";
        assert_eq!(
            parse(text),
            vec![entry("露娜", "ㄌㄨˋ ㄋㄚˋ", 0), entry("一下", "ㄧˊ ㄒㄧㄚˋ", 0)]
        );
    }

    #[test]
    fn words_that_would_break_the_file_are_refused() {
        assert!(render(&[entry("露,娜", "ㄌㄨˋ ㄋㄚˋ", 0)]).is_err());
        assert!(render(&[entry("露娜", "abc", 0)]).is_err());
    }
}
