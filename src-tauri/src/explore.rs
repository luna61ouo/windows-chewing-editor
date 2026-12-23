// SPDX-FileCopyrightText: 2025-2026 Chewing Project Authors
//
// SPDX-License-Identifier: GPL-3.0-or-later

use std::path::PathBuf;

use anyhow::Result;
use chewing::SearchPath;
use serde::Serialize;

#[derive(Serialize)]
pub(super) struct DictionaryItem {
    category: String,
    name: String,
    path: String,
}

#[derive(Serialize)]
pub struct DictionaryInfo {
    name: String,
    copyright: String,
    license: String,
    version: String,
    software: String,
}

#[tauri::command]
pub(super) fn explore() -> Result<Vec<DictionaryItem>, String> {
    fn inner() -> Result<Vec<DictionaryItem>> {
        let mut files = vec![];
        let sp = SearchPath::from_env();
        files.extend(sp.find_file("static_dict.bin").map(|p| DictionaryItem {
            category: "內建".to_string(),
            name: "基礎詞庫".to_string(),
            path: p.display().to_string(),
        }));
        files.extend(sp.find_user_file("user_dict.csv").map(|p| DictionaryItem {
            category: "個人".to_string(),
            name: "我的詞庫".to_string(),
            path: p.display().to_string(),
        }));
        files.extend(
            sp.find_user_file("history_dict.bin")
                .map(|p| DictionaryItem {
                    category: "個人".to_string(),
                    name: "常用詞紀錄".to_string(),
                    path: p.display().to_string(),
                }),
        );
        Ok(files)
    }

    inner().map_err(|e| format!("{:#}", e))
}

#[tauri::command]
pub(super) fn info(path: String) -> Result<DictionaryInfo, String> {
    fn inner(path: String) -> Result<DictionaryInfo> {
        let path = PathBuf::from(path);
        let name = path.file_name().and_then(|os| os.to_str());
        match name {
            Some("static_dict.bin") => Ok(DictionaryInfo {
                name: "基礎詞庫".to_string(),
                copyright: "N/A".to_string(),
                license: "N/A".to_string(),
                version: "N/A".to_string(),
                software: "N/A".to_string(),
            }),
            Some("user_dict.csv") => Ok(DictionaryInfo {
                name: "我的詞庫".to_string(),
                copyright: "N/A".to_string(),
                license: "N/A".to_string(),
                version: "N/A".to_string(),
                software: "N/A".to_string(),
            }),
            Some("history_dict.bin") => Ok(DictionaryInfo {
                name: "常用詞紀錄".to_string(),
                copyright: "N/A".to_string(),
                license: "N/A".to_string(),
                version: "N/A".to_string(),
                software: "N/A".to_string(),
            }),
            _ => Ok(DictionaryInfo {
                name: "未知".to_string(),
                copyright: "N/A".to_string(),
                license: "N/A".to_string(),
                version: "N/A".to_string(),
                software: "N/A".to_string(),
            }),
        }
    }
    inner(path).map_err(|e| format!("{:#}", e))
}
