// SPDX-FileCopyrightText: 2025-2026 Chewing Project Authors
//
// SPDX-License-Identifier: GPL-3.0-or-later

use std::fs::File;
use std::io::{BufWriter, Write};
use std::ops::Not;
use std::path::Path;
use std::str::FromStr;

use anyhow::Result;
use anyhow::bail;
use chewing::SearchPath;
use chewing::dictionary::StringTable;
use chewing::lm::StaticDict;
use chewing::user::UserDict;
use chewing::{
    editor::zhuyin_layout::{Standard, SyllableEditor},
    input::keymap::{QWERTY_MAP, map_ascii},
    zhuyin::Syllable,
};
use chewing_tip_core::config::Config;
use serde::{Deserialize, Serialize};

#[derive(Deserialize, Serialize)]
pub(super) struct Entry {
    word: String,
    bopomofo: String,
    boost: i8,
}

fn load_user<P>(path: P) -> Result<Vec<Entry>>
where
    P: AsRef<Path>,
{
    let mut res = vec![];
    let mut st = StringTable::new();
    let dict = UserDict::open(path, &mut st)?;
    for (syllables, words) in dict.iter() {
        for entry in words {
            let Some(word) = st.get_text(entry.wid) else {
                continue;
            };
            res.push(Entry {
                word: word.to_string(),
                bopomofo: syllables.to_string(),
                boost: entry.boost,
            })
        }
    }
    Ok(res)
}

fn load_static_dict<P>(path: P) -> Result<Vec<Entry>>
where
    P: AsRef<Path>,
{
    let sp = SearchPath::from_env();
    let Some(string_table_path) = sp.find_file("static_words.bin") else {
        bail!("無法讀取內建字典檔");
    };
    let st = StringTable::open(string_table_path)?;
    let mut res = vec![];
    let dict = StaticDict::open(path)?;
    for (syllables, entry) in dict.iter() {
        let Some(word) = st.get_text(entry.wid) else {
            continue;
        };
        res.push(Entry {
            word: word.to_string(),
            bopomofo: syllables.to_string(),
            boost: 0,
        })
    }
    Ok(res)
}

#[tauri::command]
pub(super) fn load(path: String) -> Result<Vec<Entry>, String> {
    fn inner(path: String) -> Result<Vec<Entry>> {
        if path.ends_with(".csv") {
            load_user(path)
        } else if path.ends_with("static_dict.bin") {
            load_static_dict(path)
        } else if path.ends_with("history_dict.bin") {
            bail!("🚧 目前尚未支援檢視此檔案 🚧".to_owned())
        } else {
            bail!("不支援的檔案格式".to_owned())
        }
    }
    inner(path).map_err(|e| format!("{:#}", e))
}

#[tauri::command]
pub(super) fn save(path: String, entries: Vec<Entry>) -> Result<(), String> {
    fn inner(path: String, entries: Vec<Entry>) -> Result<()> {
        let file = File::create(path)?;
        let mut writer = BufWriter::new(file);
        for entry in entries {
            writeln!(
                writer,
                "{},{},{}",
                entry.word,
                entry.bopomofo.replace("␣", " ").replace("一", "ㄧ").trim(),
                entry.boost
            )?;
        }
        writer.flush()?;
        let _ = writer.into_inner();
        // HACK trigger reload
        let cfg = Config::from_reg()?;
        cfg.save_reg();
        Ok(())
    }
    inner(path, entries).map_err(|e| format!("{:#}", e))
}

#[tauri::command]
pub(super) fn validate(bopomofo: String) -> Result<(), String> {
    fn inner(bopomofo: String) -> Result<()> {
        if bopomofo.is_empty() {
            bail!("注音不可為空白");
        }
        for syl in bopomofo
            .replace("␣", " ")
            // number one vs. bopomofo I
            .replace("一", "ㄧ")
            .trim()
            .split_whitespace()
            .map(|cluster| Syllable::from_str(&cluster))
        {
            syl?;
        }
        Ok(())
    }
    inner(bopomofo).map_err(|e| format!("不是正確的注音\n注意：字與字之間須有空格分開\n\n{:#}", e))
}

#[tauri::command]
pub(super) fn map_bopomofo(input: String) -> Result<String, String> {
    fn inner(input: &str) -> Result<String> {
        let mut output = String::new();
        for ch in input.chars() {
            if ch.is_ascii() && ch.is_whitespace().not() {
                let mut ed = Standard::new();
                let ev = map_ascii(&QWERTY_MAP, ch as u8);
                ed.key_press(ev);
                output.push_str(&ed.read().to_string());
            } else {
                output.push(ch);
            }
        }
        Ok(output)
    }
    inner(&input).map_err(|e| format!("無法翻譯輸入的按鍵為注音：{input}, {e:#}"))
}
