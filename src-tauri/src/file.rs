// SPDX-FileCopyrightText: 2025-2026 Chewing Project Authors
//
// SPDX-License-Identifier: GPL-3.0-or-later

use std::{fs::File, path::Path};

use anyhow::{Context, Result};
use chewing::{SearchPath, dictionary::StringTable, user::UserDict, zhuyin::SyllableVec};
use chewing_13::dictionary::Dictionary;

fn import_chewing_v3<P>(path: P) -> Result<UserDict>
where
    P: AsRef<Path>,
{
    use chewing_13::dictionary::Trie;

    let dict = Trie::open(path)?;
    let mut st = StringTable::new();
    let mut user_dict = UserDict::new();
    for entry in dict.entries() {
        let mut syllables = SyllableVec::new();
        for syl in entry.0 {
            syllables.push(syl.to_u16().try_into()?)?;
        }
        user_dict.insert(&syllables, st.intern(entry.1.as_str()));
    }
    Ok(user_dict)
}

fn import_sqlite<P>(path: P) -> Result<UserDict>
where
    P: AsRef<Path>,
{
    use chewing_13::dictionary::SqliteDictionary;

    let dict = SqliteDictionary::open(path)?;
    let mut st = StringTable::new();
    let mut user_dict = UserDict::new();
    for entry in dict.entries() {
        let mut syllables = SyllableVec::new();
        for syl in entry.0 {
            syllables.push(syl.to_u16().try_into()?)?;
        }
        user_dict.insert(&syllables, st.intern(entry.1.as_str()));
    }
    Ok(user_dict)
}

#[tauri::command]
pub(super) fn import_file(path: String) -> Result<(), String> {
    fn inner(path: String) -> Result<()> {
        let mut string_table = StringTable::new();
        let imported = if path.ends_with(".sqlite") || path.ends_with(".sqlite3") {
            import_sqlite(path)?
        } else if path.ends_with(".dat") {
            import_chewing_v3(path)?
        } else {
            UserDict::open(path, &mut string_table)?
        };
        let sp = SearchPath::from_env();
        let user_dict_path = match sp.find_user_file("user_dict.csv") {
            Some(path) => path,
            None => sp
                .user_file_path("user_dict.csv")
                .context("無法初始化使用者詞庫")?,
        };
        imported.to_writer(&string_table, File::create(user_dict_path)?)?;
        Ok(())
    }
    inner(path)
        .context("檔案匯入失敗")
        .map_err(|e| format!("{:#}", e))
}

#[tauri::command]
pub(super) fn export_file(path: String) -> Result<(), String> {
    fn inner(path: String) -> Result<()> {
        let sp = SearchPath::from_env();
        let user_dict_path = match sp.find_user_file("user_dict.csv") {
            Some(path) => path,
            None => sp
                .user_file_path("user_dict.csv")
                .context("無法初始化使用者詞庫")?,
        };
        let mut string_table = StringTable::new();
        let user_dict = UserDict::open(user_dict_path, &mut string_table)?;
        user_dict.to_writer(&string_table, File::create(path)?)?;
        Ok(())
    }
    inner(path)
        .context("檔案匯出失敗")
        .map_err(|e| format!("{:#}", e))
}
