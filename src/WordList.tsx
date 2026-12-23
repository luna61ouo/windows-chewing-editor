// SPDX-License-Identifier: GPL-3.0-or-later

import { Button, Input, Link, makeStyles, Text, tokens } from "@fluentui/react-components";
import { message } from "@tauri-apps/plugin-dialog";
import { ReactNode, useState } from "react";

export const showError = (e: unknown) => message(String(e), { title: "錯誤", kind: "error" });

export const useWordListStyles = makeStyles({
  page: { display: "flex", flexDirection: "column", gap: "12px", padding: "16px", flex: 1, minHeight: 0 },
  addRow: { display: "flex", gap: "8px" },
  grow: { flex: 1 },
  bar: { display: "flex", alignItems: "center", gap: "8px" },
  list: {
    flex: 1,
    minHeight: 0,
    overflowY: "auto",
    border: `1px solid ${tokens.colorNeutralStroke2}`,
    borderRadius: tokens.borderRadiusMedium,
  },
  row: {
    display: "flex",
    alignItems: "center",
    gap: "16px",
    padding: "4px 8px 4px 16px",
    borderBottom: `1px solid ${tokens.colorNeutralStroke3}`,
    ":hover": { backgroundColor: tokens.colorNeutralBackground1Hover },
  },
  word: { minWidth: "9em", fontWeight: tokens.fontWeightSemibold },
  detail: { flex: 1, color: tokens.colorNeutralForeground2 },
  note: { color: tokens.colorPaletteRedForeground1 },
  empty: { padding: "32px", textAlign: "center", color: tokens.colorNeutralForeground3 },
});

export type Row = { key: string; text: string; detail?: string; note?: string; extra?: ReactNode };

// Long lists stay quick without a virtual grid: past this, use the search box.
const MAX_ROWS = 300;

export function WordList(props: {
  rows: Row[];
  unit: string;
  empty: string;
  status: string;
  idle?: string;
  onRemove: (row: Row) => void;
  onUndo?: () => void;
  actions?: ReactNode;
}) {
  const styles = useWordListStyles();
  const [filter, setFilter] = useState("");
  const needle = filter.trim().toLowerCase();
  const shown = props.rows.filter((r) => `${r.text} ${r.detail ?? ""}`.toLowerCase().includes(needle));

  return (
    <>
      <div className={styles.bar}>
        <Input
          className={styles.grow}
          placeholder={`搜尋（共 ${props.rows.length} ${props.unit}）`}
          value={filter}
          onChange={(_e, d) => setFilter(d.value)}
        />
        {props.actions}
      </div>
      <div className={styles.list}>
        {shown.slice(0, MAX_ROWS).map((row) => (
          <div key={row.key} className={styles.row}>
            <Text className={styles.word}>{row.text}</Text>
            <Text className={styles.detail}>
              {row.detail}
              {row.note && <span className={styles.note}>{row.note}</span>}
            </Text>
            {row.extra}
            <Button appearance="subtle" aria-label={`刪除 ${row.text}`} onClick={() => props.onRemove(row)}>
              刪除
            </Button>
          </div>
        ))}
        {shown.length === 0 && (
          <div className={styles.empty}>{props.rows.length === 0 ? props.empty : "找不到符合的。"}</div>
        )}
        {shown.length > MAX_ROWS && (
          <div className={styles.empty}>還有 {shown.length - MAX_ROWS} 個沒列出來，用上面的搜尋找。</div>
        )}
      </div>
      <Text style={{ minHeight: "1.5em" }}>
        {props.status || props.idle || "加入和刪除都會馬上存好，不用另外存檔。"}
        {props.onUndo && (
          <Link style={{ marginLeft: "8px" }} onClick={props.onUndo}>
            復原
          </Link>
        )}
      </Text>
    </>
  );
}
