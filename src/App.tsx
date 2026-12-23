// SPDX-FileCopyrightText: 2025-2026 Chewing Project Authors
//
// SPDX-License-Identifier: GPL-3.0-or-later

import React from "react";
import { Tab, TabList } from "@fluentui/react-components";
import { invoke } from "@tauri-apps/api/core";
import ChineseWords from "./ChineseWords";
import EnglishWords from "./EnglishWords";
import LearnedWords from "./LearnedWords";
import Transfer from "./Transfer";
import { showError } from "./WordList";

function App() {
  const [chosen, setTab] = React.useState("english");
  const [learns, setLearns] = React.useState(false);
  // counted up to have the lists read again
  const [imports, setImports] = React.useState(0);
  const tab = chosen === "learned" && !learns ? "english" : chosen;

  // Asked again on coming back to this window: the setting is in another one.
  React.useEffect(() => {
    const ask = () => {
      invoke("learns_english_words")
        .then((on) => setLearns(on as boolean))
        .catch(showError);
    };
    ask();
    window.addEventListener("focus", ask);
    return () => window.removeEventListener("focus", ask);
  }, []);

  return (
    <div style={{ display: "flex", flexDirection: "column", height: "100vh" }}>
      <div style={{ display: "flex", alignItems: "center", gap: "8px", paddingRight: "16px" }}>
        <TabList
          size="large"
          style={{ flex: 1 }}
          selectedValue={tab}
          onTabSelect={(_e, data) => setTab(data.value as string)}
        >
          <Tab value="english">英文字</Tab>
          {learns && <Tab value="learned">自動學的</Tab>}
          <Tab value="chinese">中文詞</Tab>
        </TabList>
        <Transfer learns={learns} onImported={() => setImports(imports + 1)} />
      </div>
      {tab === "english" && <EnglishWords key={imports} />}
      {tab === "learned" && <LearnedWords key={imports} />}
      {tab === "chinese" && <ChineseWords key={imports} />}
    </div>
  );
}

export default App;
