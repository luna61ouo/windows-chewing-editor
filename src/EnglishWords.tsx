// SPDX-License-Identifier: GPL-3.0-or-later

import { Button, Input, Text, tokens } from "@fluentui/react-components";
import { useState } from "react";
import { useWords } from "./useWords";
import { Row, useWordListStyles, WordList } from "./WordList";

// Same rule as is_usable() in chewing_tip_core/src/english_words.rs.
const USABLE = /^[A-Za-z0-9.,/;-]{1,64}$/;
const split = (text: string) => text.split(/\s+/).filter((w) => w !== "");

function EnglishWords() {
  const styles = useWordListStyles();
  const { words, status, setStatus, commit, remove, undo } = useWords("load_english_words", "save_english_words");
  const [input, setInput] = useState("");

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
    setInput("");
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
        onUndo={undo}
      />
    </div>
  );
}

export default EnglishWords;
