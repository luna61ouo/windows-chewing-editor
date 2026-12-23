// SPDX-License-Identifier: GPL-3.0-or-later

import {
  Button,
  Checkbox,
  Dialog,
  DialogActions,
  DialogBody,
  DialogContent,
  DialogSurface,
  DialogTitle,
  Text,
  tokens,
} from "@fluentui/react-components";
import { invoke } from "@tauri-apps/api/core";
import { open, save } from "@tauri-apps/plugin-dialog";
import { useState } from "react";
import { showError } from "./WordList";

type Kind = "english" | "learned" | "chinese";
type Counts = Record<Kind, number>;
type Found = { total: Counts; new: Counts; skipped: number };
type Asking =
  | { to: "export"; counts: Counts }
  | { to: "import"; path: string; found: Found }
  | { to: "tell"; title: string; text: string; imported?: boolean };

const KINDS: [Kind, string, string][] = [
  ["english", "英文字", "個字"],
  ["learned", "自動學的", "個字"],
  ["chinese", "中文詞", "個詞"],
];
const fileName = (path: string) => path.split(/[\\/]/).pop();
const list = (counts: Counts) =>
  KINDS.filter(([kind]) => counts[kind] > 0)
    .map(([kind, name, unit]) => `${name} ${counts[kind]} ${unit}`)
    .join("、");

/// All the lists go into one file, and come back from one; the user ticks which.
function Transfer(props: { learns: boolean; onImported: () => void }) {
  const [asking, setAsking] = useState<Asking>();
  const [ticked, setTicked] = useState<Record<Kind, boolean>>({ english: false, learned: false, chinese: false });
  const [busy, setBusy] = useState(false);

  const show = (next: Asking, offered: Counts) => {
    setTicked({ english: offered.english > 0, learned: offered.learned > 0, chinese: offered.chinese > 0 });
    setAsking(next);
  };
  const attempt = async (work: () => Promise<void>) => {
    // Not by disabling the buttons: that would take the focus out of the dialog.
    if (busy) return;
    setBusy(true);
    try {
      await work();
    } catch (e) {
      await showError(e);
    } finally {
      setBusy(false);
    }
  };

  // The lists are only read again now: their input box takes the focus when they are.
  const close = () => {
    if (busy) return;
    setAsking(undefined);
    if (asking?.to === "tell" && asking.imported) props.onImported();
  };

  const askExport = () =>
    attempt(async () => {
      const counts = (await invoke("library_counts")) as Counts;
      show({ to: "export", counts }, counts);
    });

  const askImport = () =>
    attempt(async () => {
      const path = await open({ multiple: false, filters: [{ name: "字庫", extensions: ["txt", "csv"] }] });
      if (!path) return;
      const found = (await invoke("inspect_library", { path })) as Found;
      show({ to: "import", path, found }, { ...found.new, learned: props.learns ? found.new.learned : 0 });
    });

  const doExport = (counts: Counts) =>
    attempt(async () => {
      const path = await save({
        defaultPath: "露娜輸入法字庫.txt",
        filters: [{ name: "字庫", extensions: ["txt"] }],
      });
      if (!path) return;
      await invoke("export_library", { path, kinds: ticked });
      const saved = { ...counts };
      for (const [kind] of KINDS) if (!ticked[kind]) saved[kind] = 0;
      setAsking({ to: "tell", title: "匯出好了", text: `${list(saved)}，都在「${fileName(path)}」裡。` });
    });

  const doImport = (path: string) =>
    attempt(async () => {
      const added = (await invoke("import_library", { path, kinds: ticked })) as Counts;
      setAsking({ to: "tell", title: "匯入好了", text: `加進了${list(added)}，原有的都還在。`, imported: true });
    });

  const box = (kind: Kind, label: string, usable: boolean) => (
    <Checkbox
      key={kind}
      label={label}
      disabled={!usable}
      checked={ticked[kind]}
      onChange={(_e, d) => setTicked({ ...ticked, [kind]: d.checked === true })}
    />
  );

  const body = () => {
    if (asking?.to === "export") {
      const { counts } = asking;
      return {
        title: "要匯出哪些？",
        boxes: KINDS.filter(([kind]) => kind !== "learned" || props.learns).map(([kind, name, unit]) =>
          box(kind, counts[kind] > 0 ? `${name}（${counts[kind]} ${unit}）` : `${name}（還沒有）`, counts[kind] > 0),
        ),
        note: "勾起來的會放進同一份檔案。",
        go: "匯出...",
        run: () => doExport(counts),
      };
    }
    if (asking?.to === "import") {
      const { path, found } = asking;
      const about = (kind: Kind, unit: string) => {
        if (kind === "learned" && !props.learns) return "要先在實驗性設定打開「自動學會被吃掉的英文字」";
        if (found.new[kind] === 0) return "這台都已經有了";
        return `${found.new[kind]} ${unit}是新的`;
      };
      return {
        title: "要匯入哪些？",
        boxes: KINDS.filter(([kind]) => found.total[kind] > 0).map(([kind, name, unit]) =>
          box(
            kind,
            `${name}（${found.total[kind]} ${unit}，${about(kind, unit)}）`,
            found.new[kind] > 0 && (kind !== "learned" || props.learns),
          ),
        ),
        note:
          `只會加新的，原有的不會改、也不會刪。` + (found.skipped > 0 ? `檔案裡有 ${found.skipped} 行看不懂，會跳過。` : ""),
        go: "匯入",
        run: () => doImport(path),
      };
    }
  };
  const question = body();

  return (
    <>
      <Button onClick={askImport}>匯入...</Button>
      <Button onClick={askExport}>匯出...</Button>
      <Dialog open={asking !== undefined} onOpenChange={(_e, d) => !d.open && close()}>
        <DialogSurface style={{ maxWidth: "480px" }}>
          <DialogBody>
            <DialogTitle>{asking?.to === "tell" ? asking.title : question?.title}</DialogTitle>
            <DialogContent style={{ display: "flex", flexDirection: "column", gap: "4px" }}>
              {asking?.to === "import" && <Text>「{fileName(asking.path)}」裡面有：</Text>}
              {question?.boxes}
              {question && <Text style={{ color: tokens.colorNeutralForeground2 }}>{question.note}</Text>}
              {asking?.to === "tell" && <Text>{asking.text}</Text>}
            </DialogContent>
            <DialogActions>
              {question && (
                <Button
                  appearance="primary"
                  disabled={!KINDS.some(([kind]) => ticked[kind])}
                  onClick={question.run}
                >
                  {question.go}
                </Button>
              )}
              <Button key={question ? "cancel" : "ok"} autoFocus={!question} onClick={close}>
                {question ? "取消" : "好"}
              </Button>
            </DialogActions>
          </DialogBody>
        </DialogSurface>
      </Dialog>
    </>
  );
}

export default Transfer;
