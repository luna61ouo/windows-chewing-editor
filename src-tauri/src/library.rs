// SPDX-License-Identifier: GPL-3.0-or-later

//! The word lists as one file to export and import, and what importing adds. Plain text, so
//! it can be read and edited anywhere:
//!
//! ```text
//! # 露娜輸入法字庫
//! [英文字]
//! FORMOVA
//! [自動學的]
//! kicad
//! [中文詞]
//! 露娜,ㄌㄨˋ ㄋㄚˋ,0
//! ```
//!
//! Up to 26.12.832 English words and Chinese words were exported to a file each, without the
//! lines in brackets; those are told apart by what each line looks like.

use std::collections::HashSet;

use anyhow::{Context, Result, bail};
use chewing::user::UserDict;
use chewing::zhuyin::SyllableVec;
use chewing_tip_core::english_words;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
pub(super) struct Entry {
    word: String,
    bopomofo: String,
    boost: i8,
}

pub(super) fn parse_chinese(text: &str) -> Vec<Entry> {
    text.lines().filter_map(chinese_line).collect()
}

fn chinese_line(line: &str) -> Option<Entry> {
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
}

pub(super) fn render_chinese(entries: &[Entry]) -> Result<String> {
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

const TITLE: &str = "# 露娜輸入法字庫";
const ENGLISH: &str = "[英文字]";
const LEARNED: &str = "[自動學的]";
const CHINESE: &str = "[中文詞]";

/// Which lists to export or import, as ticked by the user.
#[derive(Clone, Copy, Debug, Deserialize)]
pub(super) struct Kinds {
    pub(super) english: bool,
    pub(super) learned: bool,
    pub(super) chinese: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize)]
pub(super) struct Counts {
    english: usize,
    learned: usize,
    chinese: usize,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct Library {
    pub(super) english: Vec<String>,
    pub(super) learned: Vec<String>,
    pub(super) chinese: Vec<Entry>,
}

impl Library {
    pub(super) fn counts(&self) -> Counts {
        Counts {
            english: self.english.len(),
            learned: self.learned.len(),
            chinese: self.chinese.len(),
        }
    }

    /// Lists that were not asked for are left out, brackets and all.
    pub(super) fn render(&self, kinds: Kinds) -> Result<String> {
        let mut out = format!("{TITLE}\n");
        for (wanted, name, words) in [
            (kinds.english, ENGLISH, &self.english),
            (kinds.learned, LEARNED, &self.learned),
        ] {
            if wanted {
                out.push_str(&format!("\n{name}\n"));
                out.extend(words.iter().map(|w| format!("{w}\n")));
            }
        }
        if kinds.chinese {
            out.push_str(&format!("\n{CHINESE}\n{}", render_chinese(&self.chinese)?));
        }
        Ok(out)
    }

    /// Also returns how many lines made no sense.
    pub(super) fn parse(text: &str) -> (Library, usize) {
        let mut found = Library::default();
        let mut skipped = 0;
        let mut section = None;
        for line in text.trim_start_matches('\u{feff}').lines().map(str::trim) {
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            if line.starts_with('[') && line.ends_with(']') {
                section = Some(line);
                continue;
            }
            match (section, chinese_line(line)) {
                (Some(CHINESE) | None, Some(entry)) => found.chinese.push(entry),
                (Some(ENGLISH), _) => found.english.push(line.into()),
                (Some(LEARNED), _) => found.learned.push(line.into()),
                (None, None) if line.is_ascii() => found.english.push(line.into()),
                _ => skipped += 1,
            }
        }
        for words in [&mut found.english, &mut found.learned] {
            *words = lines(&english_words::normalize(&words.join("\n")));
        }
        let mut seen = HashSet::new();
        found.chinese.retain(|e| seen.insert(key(e)));
        (found, skipped)
    }

    /// What of `other` is not here yet. Nothing already here is ever changed by an import.
    pub(super) fn missing(&self, other: &Library) -> Library {
        let spelled = |lists: &[&Vec<String>]| -> HashSet<String> {
            lists
                .iter()
                .flat_map(|l| l.iter())
                .map(|w| w.to_lowercase())
                .collect()
        };
        let new_words = |words: &[String], have: HashSet<String>| -> Vec<String> {
            let is_new = |w: &&String| !have.contains(&w.to_lowercase());
            words.iter().filter(is_new).cloned().collect()
        };
        let have: HashSet<_> = self.chinese.iter().map(key).collect();
        let is_new = |e: &&Entry| !have.contains(&key(e));
        Library {
            english: new_words(&other.english, spelled(&[&self.english])),
            // no need to pick up on its own what the user already added
            learned: new_words(&other.learned, spelled(&[&self.english, &self.learned])),
            chinese: other.chinese.iter().filter(is_new).cloned().collect(),
        }
    }
}

fn key(entry: &Entry) -> (String, String) {
    (entry.word.clone(), entry.bopomofo.clone())
}

pub(super) fn lines(text: &str) -> Vec<String> {
    text.lines().map(str::to_string).collect()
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
        let entries = vec![
            entry("露娜", "ㄌㄨˋ ㄋㄚˋ", 0),
            entry("泡殼", "ㄆㄠˋ ㄎㄜˊ", -100),
        ];
        assert_eq!(parse_chinese(&render_chinese(&entries).unwrap()), entries);
    }

    #[test]
    fn unusable_lines_are_skipped() {
        let text = "露娜, ㄌㄨˋ  ㄋㄚˋ\r\n\r\n沒有注音\n錯的,abc,0\n一下,一ˊ ㄒ一ㄚˋ,300\n";
        assert_eq!(
            parse_chinese(text),
            vec![
                entry("露娜", "ㄌㄨˋ ㄋㄚˋ", 0),
                entry("一下", "ㄧˊ ㄒㄧㄚˋ", 0)
            ]
        );
    }

    #[test]
    fn words_that_would_break_the_file_are_refused() {
        assert!(render_chinese(&[entry("露,娜", "ㄌㄨˋ ㄋㄚˋ", 0)]).is_err());
        assert!(render_chinese(&[entry("露娜", "abc", 0)]).is_err());
    }

    const ALL: Kinds = Kinds {
        english: true,
        learned: true,
        chinese: true,
    };

    fn library(english: &str, learned: &str, chinese: &[Entry]) -> Library {
        let words = |s: &str| {
            s.split(' ')
                .filter(|w| !w.is_empty())
                .map(str::to_string)
                .collect()
        };
        Library {
            english: words(english),
            learned: words(learned),
            chinese: chinese.to_vec(),
        }
    }

    #[test]
    fn one_file_and_back() {
        let all = library(
            "FORMOVA LM3886",
            "kicad",
            &[entry("露娜", "ㄌㄨˋ ㄋㄚˋ", 50)],
        );
        let text = all.render(ALL).unwrap();
        assert_eq!(
            text,
            "# 露娜輸入法字庫\n\n[英文字]\nFORMOVA\nLM3886\n\n[自動學的]\nkicad\n\n[中文詞]\n露娜,ㄌㄨˋ ㄋㄚˋ,50\n"
        );
        assert_eq!(Library::parse(&text), (all.clone(), 0));
        // as Notepad would save it
        let edited = format!("\u{feff}{}", text.replace('\n', "\r\n"));
        assert_eq!(Library::parse(&edited), (all, 0));
    }

    #[test]
    fn only_what_was_ticked_is_in_the_file() {
        let all = library("FORMOVA", "kicad", &[entry("露娜", "ㄌㄨˋ ㄋㄚˋ", 0)]);
        let only = |kinds| Library::parse(&all.render(kinds).unwrap()).0;
        assert_eq!(
            only(Kinds {
                learned: false,
                ..ALL
            })
            .counts(),
            Counts {
                english: 1,
                learned: 0,
                chinese: 1
            }
        );
        assert_eq!(
            only(Kinds {
                english: false,
                chinese: false,
                ..ALL
            }),
            library("", "kicad", &[])
        );
    }

    #[test]
    fn files_from_before_there_was_one_file() {
        let (words, skipped) = Library::parse("FORMOVA\nwi-fi\nClaude Code\nformova\n");
        assert_eq!(
            (words.english, skipped),
            (
                vec!["FORMOVA".into(), "wi-fi".into(), "Claude Code".into()],
                0
            )
        );
        let (words, skipped) = Library::parse(
            "\u{feff}露娜,ㄌㄨˋ ㄋㄚˋ,0\n3D列印,ㄙㄢ ㄉㄧˋ ㄌㄧㄝˋ ㄧㄣˋ\n沒有注音\n",
        );
        assert_eq!(
            (words.counts(), skipped),
            (
                Counts {
                    english: 0,
                    learned: 0,
                    chinese: 2
                },
                1
            )
        );
    }

    #[test]
    fn strange_lines_are_counted_not_imported() {
        let text = "# 註解\n[英文字]\nPi\n[以後才有的]\nabc\n[中文詞]\n露娜,abc\n露娜,ㄌㄨˋ ㄋㄚˋ\n露娜,ㄌㄨˋ ㄋㄚˋ,9\n";
        assert_eq!(
            Library::parse(text),
            (library("Pi", "", &[entry("露娜", "ㄌㄨˋ ㄋㄚˋ", 0)]), 2)
        );
        assert_eq!(Library::parse(""), (Library::default(), 0));
    }

    #[test]
    fn importing_only_adds() {
        let here = library("FORMOVA", "kicad", &[entry("露娜", "ㄌㄨˋ ㄋㄚˋ", 100)]);
        let file = library(
            "formova Pi",
            "KiCad formova quest",
            &[
                entry("露娜", "ㄌㄨˋ ㄋㄚˋ", 0),
                entry("泡殼", "ㄆㄠˋ ㄎㄜˊ", 0),
            ],
        );
        assert_eq!(
            here.missing(&file),
            library("Pi", "quest", &[entry("泡殼", "ㄆㄠˋ ㄎㄜˊ", 0)])
        );
        assert_eq!(here.missing(&here), Library::default());
    }
}
