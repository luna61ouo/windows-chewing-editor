// SPDX-License-Identifier: GPL-3.0-or-later

//! Export and import. The window only ticks boxes; the lists themselves are read here at that
//! moment, because the input method or a sync may have changed them since the window showed them.

use std::fs;

use anyhow::{Context, Result, anyhow, bail};
use chewing_tip_core::config::Config;
use chewing_tip_core::english_words;
use chewing_tip_core::sync::saved_something;
use serde::Serialize;

use crate::library::{Counts, Kinds, Library, lines};
use crate::{chinese, english};

/// The learned words only exist for the user while exp_learn_english_words is on.
fn here() -> Result<Library> {
    let words = |file| {
        english::load(file)
            .map(|text| lines(&text))
            .map_err(|e| anyhow!(e))
    };
    Ok(Library {
        english: words(english_words::FILENAME)?,
        learned: match english::learns_english_words() {
            true => words(english_words::LEARNED_FILENAME)?,
            false => vec![],
        },
        chinese: chinese::load()?,
    })
}

fn said<T>(result: Result<T>) -> Result<T, String> {
    result.map_err(|e| format!("{e:#}"))
}

#[tauri::command]
pub(super) fn library_counts() -> Result<Counts, String> {
    said(here().map(|library| library.counts()))
}

#[tauri::command]
pub(super) fn export_library(path: String, kinds: Kinds) -> Result<(), String> {
    said((|| {
        // The mark in front and the line ends are for old Windows programs.
        let text = here()?.render(kinds)?.replace('\n', "\r\n");
        fs::write(path, format!("\u{feff}{text}")).context("無法寫入檔案")
    })())
}

#[derive(Serialize)]
pub(super) struct Found {
    total: Counts,
    new: Counts,
    skipped: usize,
}

/// What is in a file, before anything is imported.
#[tauri::command]
pub(super) fn inspect_library(path: String) -> Result<Found, String> {
    said((|| {
        let (found, skipped) = Library::parse(&english::read_text(&path)?);
        if found == Library::default() {
            bail!(
                "這份檔案裡沒有可以匯入的字。\n\n要是從這裡匯出的字庫，或一行一個英文字、一行一個「詞,注音」的文字檔。"
            );
        }
        Ok(Found {
            total: found.counts(),
            new: here()?.missing(&found).counts(),
            skipped,
        })
    })())
}

/// Returns how many words were added to each list.
#[tauri::command]
pub(super) fn import_library(path: String, kinds: Kinds) -> Result<Counts, String> {
    said((|| {
        let mut here = here()?;
        let mut new = here.missing(&Library::parse(&english::read_text(&path)?).0);
        if !kinds.english {
            new.english.clear();
        }
        if !kinds.learned || !english::learns_english_words() {
            new.learned.clear();
        }
        if !kinds.chinese {
            new.chinese.clear();
        }
        let added = new.counts();
        if !new.english.is_empty() {
            here.english.append(&mut new.english);
            Config::save_english_words(&here.english.join("\n"))
                .map_err(|e| anyhow!("無法儲存英文字：{e}"))?;
        }
        if !new.learned.is_empty() {
            here.learned.append(&mut new.learned);
            Config::save_learned_words(&here.learned.join("\n"))
                .map_err(|e| anyhow!("無法儲存自動學的字：{e}"))?;
        }
        if !new.chinese.is_empty() {
            here.chinese.append(&mut new.chinese);
            chinese::save(&here.chinese)?;
        }
        saved_something();
        Ok(added)
    })())
}
