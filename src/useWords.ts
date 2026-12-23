// SPDX-License-Identifier: GPL-3.0-or-later

import { invoke } from "@tauri-apps/api/core";
import { useCallback, useEffect, useState } from "react";
import { showError } from "./WordList";

export const lines = (text: string) => text.split("\n").filter((w) => w !== "");

/// One of the word files, a word a line. Every change is written right away, on top of what
/// the file holds now: the input method or a sync may have changed it since this window read
/// it.
export function useWords(load: string, save: string) {
  const [words, setWords] = useState<string[]>([]);
  const [status, setStatus] = useState("");
  const [removed, setRemoved] = useState<{ word: string; at: number }>();

  const reload = useCallback(() => {
    invoke(load)
      .then((text) => setWords(lines(text as string)))
      .catch(showError);
  }, [load]);
  useEffect(() => {
    reload();
    window.addEventListener("focus", reload);
    return () => window.removeEventListener("focus", reload);
  }, [reload]);

  const commit = async (change: (now: string[]) => string[], message: string) => {
    try {
      const now = lines((await invoke(load)) as string);
      setWords(lines((await invoke(save, { text: change(now).join("\n") })) as string));
      setStatus(message);
      setRemoved(undefined);
      return true;
    } catch (e) {
      await showError(e);
      return false;
    }
  };

  const remove = async (word: string) => {
    const at = words.indexOf(word);
    if (await commit((now) => now.filter((w) => w !== word), `已刪除 ${word}`)) setRemoved({ word, at });
  };

  const undo = removed && (() => {
    const { word, at } = removed;
    return commit((now) => [...now.slice(0, at), word, ...now.slice(at)], `已放回 ${word}`);
  });

  return { words, status, setStatus, commit, remove, undo };
}
