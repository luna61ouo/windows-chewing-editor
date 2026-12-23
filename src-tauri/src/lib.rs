// SPDX-FileCopyrightText: 2025-2026 Chewing Project Authors
//
// SPDX-License-Identifier: GPL-3.0-or-later

use tauri::Manager;
use tauri::menu::{MenuBuilder, SubmenuBuilder};

mod chinese;
mod english;
mod readings;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            let file_menu = SubmenuBuilder::new(app, "檔案")
                .text("quit", "結束")
                .build()?;
            let about_menu = SubmenuBuilder::new(app, "關於")
                .text("about", "關於露娜輸入法詞庫")
                .build()?;
            let menu = MenuBuilder::new(app)
                .items(&[&file_menu, &about_menu])
                .build()?;
            if let Some(window) = app.get_webview_window("main") {
                window.set_menu(menu)?;
                let app = app.handle().clone();
                window.on_menu_event(move |_window, event| match event.id().0.as_str() {
                    "about" => {
                        if let Some(about_window) = app.get_webview_window("about") {
                            about_window.show().expect("failed to show about window");
                        }
                    }
                    "quit" => {
                        app.exit(0);
                    }
                    _ => {}
                });
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            chinese::load_user_words,
            chinese::save_user_words,
            chinese::read_user_words,
            chinese::export_user_words,
            english::load_english_words,
            english::save_english_words,
            english::learns_english_words,
            english::load_learned_words,
            english::save_learned_words,
            english::merge_english_words,
            english::read_english_words,
            english::export_english_words,
            readings::suggest_readings,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
