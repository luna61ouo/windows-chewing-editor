// SPDX-License-Identifier: GPL-3.0-or-later

import { Button, Input, Text, tokens } from "@fluentui/react-components";
import { invoke } from "@tauri-apps/api/core";
import { open, save } from "@tauri-apps/plugin-dialog";
import { useEffect, useState } from "react";
import { Row, showError, useWordListStyles, WordList } from "./WordList";

// Same rule as is_usable() in chewing_tip_core/src/english_words.rs.
const USABLE = /^[A-Za-z0-9.,/;-]{1,64}$/;
const filters = [{ name: "英文字庫", extensions: ["txt"] }];
const lines = (text: string) => text.split("\n").filter((w) => w !== "");
const split = (text: string) => text.split(/\s+/).filter((w) => w !== "");

function EnglishWords() {
  const styles = useWordListStyles();
  const [words, setWords] = useState<string[]>([]);
  const [input, setInput] = useState("");
  const [status, setStatus] = useState("");
  const [removed, setRemoved] = useState<{ word: string; at: number }>();

  useEffect(() => {
    invoke("load_english_words")
      .then((text) => setWords(lines(text as string)))
      .catch(showError);
  }, []);

  // Every change is written right away, on top of what the file holds now: a sync tool may
  // have replaced it since this window read it.
  const commit = async (change: (now: string[]) => string[], message: string) => {
    try {
      const now = lines((await invoke("load_english_words")) as string);
      setWords(lines((await invoke("save_english_words", { text: change(now).join("\n") })) as string));
      setStatus(message);
      return true;
    } catch (e) {
      await showError(e);
      return false;
    }
  };

  const typed = split(input);
  const bad = typed.filter((w) => !USABLE.test(w));
  const known = new Set(words.map((w) => w.toLowerCase()));
  const fresh = typed.filter((w) => !known.has(w.toLowerCase()));

  const add = async () => {
    if (typed.length === 0 || bad.length > 0) return;
    if (fresh.length === 0) {
      setStatus(`${typed.join("、")} 已經在字庫裡`);
    } else if (!(await commit((now) => [...fresh, ...now], `已加入 ${fresh.join("、")}`))) {
      return;
    }
    setRemoved(undefined);
    setInput("");
  };

  const remove = async (word: string) => {
    const at = words.indexOf(word);
    if (await commit((now) => now.filter((w) => w !== word), `已刪除 ${word}`)) setRemoved({ word, at });
  };

  const undo = async () => {
    if (!removed) return;
    const { word, at } = removed;
    if (await commit((now) => [...now.slice(0, at), word, ...now.slice(at)], `已放回 ${word}`)) {
      setRemoved(undefined);
    }
  };

  const importWords = async () => {
    const path = await open({ multiple: false, filters });
    if (!path) return;
    try {
      const incoming = await invoke("read_english_words", { path });
      const merged = (await invoke("merge_english_words", { current: words.join("\n"), incoming })) as string;
      const fresh = lines(merged).slice(words.length);
      await commit((now) => [...now, ...fresh], `匯入了 ${fresh.length} 個新的字，原有的都還在`);
      setRemoved(undefined);
    } catch (e) {
      await showError(e);
    }
  };

  const exportWords = async () => {
    const path = await save({ defaultPath: "露娜輸入法英文字庫.txt", filters });
    if (!path) return;
    invoke("export_english_words", { path, text: words.join("\n") })
      .then(() => setStatus(`已匯出 ${words.length} 個字`))
      .catch(showError);
  };

  const rows: Row[] = words.map((word) => ({
    key: word,
    text: word,
    note: USABLE.test(word) ? undefined : "不會生效：不能有空格或中文",
  }));

  return (
    <div className={styles.page}>
      <Text>中英混打時，這裡的字按空白就會留下來，不會變成注音。大小寫照你存的樣子：打 formova 會出 FORMOVA。</Text>
      <form
        className={styles.addRow}
        onSubmit={(e) => {
          e.preventDefault();
          add();
        }}
      >
        <Input
          autoFocus
          size="large"
          className={styles.grow}
          placeholder="打一個英文字，按 Enter 加入（用空格隔開可以一次加很多個）"
          value={input}
          onChange={(_e, d) => setInput(d.value)}
        />
        <Button size="large" appearance="primary" type="submit" disabled={typed.length === 0 || bad.length > 0}>
          加入
        </Button>
      </form>
      {bad.length > 0 && (
        <Text style={{ color: tokens.colorPaletteRedForeground1 }}>
          {bad.join("、")} 不能用：只能是英文字母、數字和 - . , / ;
        </Text>
      )}
      <WordList
        rows={rows}
        unit="個字"
        empty="字庫還是空的。把常用的字加進來，例如 FORMOVA、LM3886。"
        status={status}
        onRemove={(row) => remove(row.key)}
        onUndo={removed && undo}
        actions={
          <>
            <Button onClick={importWords}>匯入...</Button>
            <Button onClick={exportWords} disabled={words.length === 0}>
              匯出...
            </Button>
          </>
        }
      />
    </div>
  );
}

export default EnglishWords;
