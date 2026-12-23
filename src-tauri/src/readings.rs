// SPDX-License-Identifier: GPL-3.0-or-later

//! Works out the bopomofo of a word from the built-in dictionary, so that adding a word
//! takes no more than typing it.

use std::collections::HashMap;
use std::sync::OnceLock;

use anyhow::{Context, Result};
use chewing::SearchPath;
use chewing::dictionary::{StringTable, WordVariant};
use chewing::lm::StaticDict;

#[derive(Default)]
struct Readings {
    /// Every reading of a character, most likely first.
    chars: HashMap<char, Vec<String>>,
    /// Words of two characters or more.
    words: HashMap<String, Vec<String>>,
    longest: usize,
}

fn rank(variant: WordVariant) -> u8 {
    match variant {
        WordVariant::Primary => 0,
        WordVariant::Secondary => 1,
        WordVariant::Uncommon => 2,
    }
}

impl Readings {
    fn open() -> Result<Readings> {
        let sp = SearchPath::from_env();
        let dict = sp
            .find_file("static_dict.bin")
            .context("找不到內建詞庫")?;
        let words = sp
            .find_file("static_words.bin")
            .context("找不到內建詞庫")?;
        let dict = StaticDict::open(dict).context("無法讀取內建詞庫")?;
        let strings = StringTable::open(words).context("無法讀取內建詞庫")?;
        Ok(Self::build(dict.iter().filter_map(|(syllables, entry)| {
            let word = strings.get_text(entry.wid)?.to_string();
            let syllables = syllables.iter().map(|s| s.to_string()).collect();
            Some((word, syllables, rank(entry.variant)))
        })))
    }

    fn build(entries: impl Iterator<Item = (String, Vec<String>, u8)>) -> Readings {
        let mut res = Readings::default();
        let mut word_rank = HashMap::new();
        // character -> reading -> (rank as a single character, words that read it this way)
        let mut seen: HashMap<char, HashMap<String, (u8, usize)>> = HashMap::new();
        for (word, syllables, rank) in entries {
            let chars: Vec<char> = word.chars().collect();
            if chars.len() != syllables.len() {
                continue;
            }
            let single = chars.len() == 1;
            for (c, syllable) in chars.iter().zip(&syllables) {
                let stat = seen
                    .entry(*c)
                    .or_default()
                    .entry(syllable.clone())
                    .or_insert((u8::MAX, 0));
                if single {
                    stat.0 = stat.0.min(rank);
                } else {
                    stat.1 += 1;
                }
            }
            if !single && word_rank.get(&word).is_none_or(|r| rank < *r) {
                res.longest = res.longest.max(chars.len());
                word_rank.insert(word.clone(), rank);
                res.words.insert(word, syllables);
            }
        }
        for (c, readings) in seen {
            let mut list: Vec<_> = readings.into_iter().collect();
            list.sort_by(|(a, (ra, na)), (b, (rb, nb))| (ra, nb, a).cmp(&(rb, na, b)));
            res.chars
                .insert(c, list.into_iter().map(|(syllable, _)| syllable).collect());
        }
        res
    }

    /// For each character of `word`, its readings with the most likely one first. A reading
    /// found in a known word (longest first, left to right) beats the character's usual one.
    fn suggest(&self, word: &str) -> Vec<Vec<String>> {
        let chars: Vec<char> = word.chars().collect();
        let mut res: Vec<Vec<String>> = chars
            .iter()
            .map(|c| self.chars.get(c).cloned().unwrap_or_default())
            .collect();
        let mut at = 0;
        while at < chars.len() {
            let longest = self.longest.min(chars.len() - at);
            let known = (2..=longest).rev().find_map(|len| {
                let part: String = chars[at..at + len].iter().collect();
                self.words.get(&part)
            });
            let Some(syllables) = known else {
                at += 1;
                continue;
            };
            for syllable in syllables {
                res[at].retain(|r| r != syllable);
                res[at].insert(0, syllable.clone());
                at += 1;
            }
        }
        res
    }
}

/// An empty list means the built-in dictionary does not know the character.
// Reading the dictionary takes a moment the first time; keep it off the window's thread.
#[tauri::command(async)]
pub(super) fn suggest_readings(word: String) -> Result<Vec<Vec<String>>, String> {
    static READINGS: OnceLock<Result<Readings, String>> = OnceLock::new();
    READINGS
        .get_or_init(|| Readings::open().map_err(|e| format!("{e:#}")))
        .as_ref()
        .map(|readings| readings.suggest(&word))
        .map_err(Clone::clone)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Readings {
        let entry = |word: &str, bopomofo: &str, rank| {
            let syllables = bopomofo.split(' ').map(String::from).collect();
            (word.to_string(), syllables, rank)
        };
        Readings::build(
            [
                entry("樂", "ㄌㄜˋ", 0),
                entry("樂", "ㄩㄝˋ", 0),
                entry("樂", "ㄧㄠˋ", 2),
                entry("快", "ㄎㄨㄞˋ", 0),
                entry("快樂", "ㄎㄨㄞˋ ㄌㄜˋ", 0),
                entry("歡樂", "ㄏㄨㄢ ㄌㄜˋ", 0),
                entry("音樂", "ㄧㄣ ㄩㄝˋ", 0),
            ]
            .into_iter(),
        )
    }

    #[test]
    fn common_reading_first() {
        assert_eq!(sample().suggest("樂"), [["ㄌㄜˋ", "ㄩㄝˋ", "ㄧㄠˋ"]]);
    }

    #[test]
    fn a_known_word_decides() {
        let got = sample().suggest("音樂快");
        assert_eq!(got[1], ["ㄩㄝˋ", "ㄌㄜˋ", "ㄧㄠˋ"]);
        assert_eq!(got[2], ["ㄎㄨㄞˋ"]);
    }

    #[test]
    fn unknown_character_is_empty() {
        assert_eq!(sample().suggest("快𠮷")[1], Vec::<String>::new());
    }

    /// READINGS_CHECK=詞,詞 cargo test -- --nocapture, with CHEWING_PATH at a real dictionary.
    #[test]
    fn real_dictionary() {
        let Ok(words) = std::env::var("READINGS_CHECK") else {
            return;
        };
        let readings = Readings::open().unwrap();
        for word in words.split(',') {
            println!("{word}\t{:?}", readings.suggest(word));
        }
    }
}
