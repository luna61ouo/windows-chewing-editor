// SPDX-License-Identifier: GPL-3.0-or-later

import { Button, Text } from "@fluentui/react-components";
import { invoke } from "@tauri-apps/api/core";
import { lines, useWords } from "./useWords";
import { Row, showError, useWordListStyles, WordList } from "./WordList";

/// Only shown while exp_learn_english_words is on.
function LearnedWords() {
  const styles = useWordListStyles();
  const { words, status, commit, remove, undo } = useWords("load_learned_words", "save_learned_words");

  // Into the other list first: if anything fails, the word is in both rather than in neither.
  const keep = async (word: string) => {
    try {
      const now = lines((await invoke("load_english_words")) as string);
      if (!now.some((w) => w.toLowerCase() === word.toLowerCase())) {
        await invoke("save_english_words", { text: [word, ...now].join("\n") });
      }
    } catch (e) {
      await showError(e);
      return;
    }
    await commit((now) => now.filter((w) => w !== word), `已把 ${word} 移到「英文字」`);
  };

  const rows: Row[] = words.map((word) => ({
    key: word,
    text: word,
    extra: (
      <Button appearance="subtle" onClick={() => keep(word)}>
        移到「英文字」
      </Button>
    ),
  }));

  return (
    <div className={styles.page}>
      <Text>
        英文後面直接接中文、英文不見了，刪掉後單獨打一次那個英文字、按 Enter 送出（或同樣的情況刪掉兩次），就會自動記在這裡，跟你自己加的分開。記錯的刪掉就好；確定要留的可以移到「英文字」。
      </Text>
      <WordList
        rows={rows}
        unit="個字"
        empty="還沒有自動學到的字。"
        status={status}
        idle="刪除和移動都會馬上存好。這一頁只有在「實驗性設定」打勾時才會出現。"
        onRemove={(row) => remove(row.key)}
        onUndo={undo}
      />
    </div>
  );
}

export default LearnedWords;
