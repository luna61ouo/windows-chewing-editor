// SPDX-License-Identifier: GPL-3.0-or-later

import { Button, Input, Select, Text } from "@fluentui/react-components";
import { invoke } from "@tauri-apps/api/core";
import { open, save } from "@tauri-apps/plugin-dialog";
import { useEffect, useState } from "react";
import { Row, showError, useWordListStyles, WordList } from "./WordList";

type Entry = { word: string; bopomofo: string; boost: number };

// The file holds -100..100; these are the steps offered, other values are kept as they are.
const BOOSTS: [number, string][] = [
  [100, "最優先"],
  [50, "優先"],
  [0, "普通"],
  [-50, "少出現"],
  [-100, "不要出現"],
];

const keyOf = (e: Entry) => `${e.word}\t${e.bopomofo}`;
const without = (list: Entry[], key: string) => list.filter((e) => keyOf(e) !== key);
// The engine keeps words of up to 10 syllables.
const MAX_CHARS = 10;

function ChineseWords() {
  const styles = useWordListStyles();
  const [entries, setEntries] = useState<Entry[]>([]);
  const [input, setInput] = useState("");
  // per character: its readings, most likely first; and which one is picked
  const [readings, setReadings] = useState<string[][]>([]);
  const [picked, setPicked] = useState<string[]>([]);
  const [status, setStatus] = useState("");
  const [removed, setRemoved] = useState<{ entry: Entry; at: number }>();

  useEffect(() => {
    invoke("load_user_words")
      .then((v) => setEntries(v as Entry[]))
      .catch(showError);
  }, []);

  const word = input.trim();
  useEffect(() => {
    let stale = false;
    if (word === "") {
      setReadings([]);
      setPicked([]);
      return;
    }
    invoke("suggest_readings", { word })
      .then((v) => {
        if (stale) return;
        const next = v as string[][];
        setReadings(next);
        setPicked(next.map((r) => r[0] ?? ""));
      })
      .catch(showError);
    return () => {
      stale = true;
    };
  }, [word]);

  const chars = [...word];
  const unknown = chars.filter((_c, i) => readings[i]?.length === 0);
  const tooLong = chars.length > MAX_CHARS;
  const ready = chars.length > 0 && !tooLong && readings.length === chars.length && unknown.length === 0;

  // The input method writes this file too (words added while typing), so every change is
  // applied to what the file holds now, not to what this window last showed.
  const commit = async (change: (now: Entry[]) => Entry[], message: string) => {
    try {
      const shown = new Map(entries.map((e, i) => [keyOf(e), i]));
      const order = (e: Entry) => shown.get(keyOf(e)) ?? entries.length;
      const now = ((await invoke("load_user_words")) as Entry[]).sort((a, b) => order(a) - order(b));
      const next = change(now);
      await invoke("save_user_words", { entries: next });
      setEntries(next);
      setStatus(message);
      return true;
    } catch (e) {
      await showError(e);
      return false;
    }
  };

  const add = async () => {
    if (!ready) return;
    const entry = { word, bopomofo: picked.join(" "), boost: 0 };
    if (entries.some((e) => keyOf(e) === keyOf(entry))) {
      setStatus(`${word} 已經在詞庫裡`);
    } else if (!(await commit((now) => [entry, ...without(now, keyOf(entry))], `已加入 ${word}（${entry.bopomofo}）`))) {
      return;
    }
    setRemoved(undefined);
    setInput("");
  };

  const remove = async (row: Row) => {
    const at = entries.findIndex((e) => keyOf(e) === row.key);
    const entry = entries[at];
    if (await commit((now) => without(now, row.key), `已刪除 ${entry.word}`)) setRemoved({ entry, at });
  };

  const undo = async () => {
    if (!removed) return;
    const { entry, at } = removed;
    const putBack = (now: Entry[]) => {
      const rest = without(now, keyOf(entry));
      return [...rest.slice(0, at), entry, ...rest.slice(at)];
    };
    if (await commit(putBack, `已放回 ${entry.word}`)) setRemoved(undefined);
  };

  // Imported words are added to the list; what is already here stays as it is.
  const importWords = async () => {
    const path = await open({
      multiple: false,
      filters: [{ name: "中文詞庫", extensions: ["csv", "dat", "sqlite", "sqlite3"] }],
    });
    if (!path) return;
    try {
      const seen = new Set(entries.map(keyOf));
      const incoming = ((await invoke("read_user_words", { path })) as Entry[]).filter((e) => {
        const fresh = !seen.has(keyOf(e));
        seen.add(keyOf(e));
        return fresh;
      });
      const addTo = (now: Entry[]) => {
        const have = new Set(now.map(keyOf));
        return [...now, ...incoming.filter((e) => !have.has(keyOf(e)))];
      };
      await commit(addTo, `匯入了 ${incoming.length} 個新的詞，原有的都還在`);
      setRemoved(undefined);
    } catch (e) {
      await showError(e);
    }
  };

  const exportWords = async () => {
    const path = await save({
      defaultPath: "露娜輸入法中文詞庫.csv",
      filters: [{ name: "中文詞庫", extensions: ["csv"] }],
    });
    if (!path) return;
    invoke("export_user_words", { path, entries })
      .then(() => setStatus(`已匯出 ${entries.length} 個詞`))
      .catch(showError);
  };

  const setBoost = (key: string, boost: number) =>
    commit((now) => now.map((e) => (keyOf(e) === key ? { ...e, boost } : e)), "已更新");

  const rows: Row[] = entries.map((e) => ({
    key: keyOf(e),
    text: e.word,
    detail: e.bopomofo,
    extra: (
      <Select
        size="small"
        aria-label={`${e.word} 的優先程度`}
        value={String(e.boost)}
        onChange={(_ev, d) => setBoost(keyOf(e), Number(d.value))}
      >
        {BOOSTS.map(([v, label]) => (
          <option key={v} value={v}>
            {label}
          </option>
        ))}
        {!BOOSTS.some(([v]) => v === e.boost) && <option value={e.boost}>{`自訂 ${e.boost}`}</option>}
      </Select>
    ),
  }));

  return (
    <div className={styles.page}>
      <Text>把常打、但輸入法選不出來的詞放進來，例如人名、產品名。</Text>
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
          placeholder="打一個詞，按 Enter 加入；注音會自動帶出來"
          value={input}
          onChange={(_e, d) => setInput(d.value)}
        />
        <Button size="large" appearance="primary" type="submit" disabled={!ready}>
          加入
        </Button>
      </form>
      {chars.length > 0 && readings.length === chars.length && (
        <div className={styles.bar} style={{ flexWrap: "wrap" }}>
          {chars.map((c, i) => (
            <span key={i} className={styles.bar}>
              <Text weight="semibold">{c}</Text>
              {readings[i].length > 1 ? (
                <Select
                  size="small"
                  aria-label={`${c} 的注音`}
                  value={picked[i]}
                  onChange={(_e, d) => setPicked(picked.map((p, j) => (j === i ? d.value : p)))}
                >
                  {readings[i].map((r) => (
                    <option key={r}>{r}</option>
                  ))}
                </Select>
              ) : (
                <Text>{readings[i][0] ?? "？"}</Text>
              )}
            </span>
          ))}
          {tooLong && <Text className={styles.note}>太長了，一個詞最多 {MAX_CHARS} 個字</Text>}
          {unknown.length > 0 && <Text className={styles.note}>內建詞庫裡沒有「{unknown.join("")}」，加不進去</Text>}
        </div>
      )}
      <WordList
        rows={rows}
        unit="個詞"
        empty="還沒有自己加的詞。"
        status={status}
        onRemove={remove}
        onUndo={removed && undo}
        actions={
          <>
            <Button onClick={importWords}>匯入...</Button>
            <Button onClick={exportWords} disabled={entries.length === 0}>
              匯出...
            </Button>
          </>
        }
      />
    </div>
  );
}

export default ChineseWords;
