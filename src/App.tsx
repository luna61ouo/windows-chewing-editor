// SPDX-FileCopyrightText: 2025-2026 Chewing Project Authors
//
// SPDX-License-Identifier: GPL-3.0-or-later

import React from "react";
import { Tab, TabList } from "@fluentui/react-components";
import ChineseWords from "./ChineseWords";
import EnglishWords from "./EnglishWords";

function App() {
  const [tab, setTab] = React.useState("english");

  return (
    <div style={{ display: "flex", flexDirection: "column", height: "100vh" }}>
      <TabList
        size="large"
        selectedValue={tab}
        onTabSelect={(_e, data) => setTab(data.value as string)}
      >
        <Tab value="english">英文字</Tab>
        <Tab value="chinese">中文詞</Tab>
      </TabList>
      {tab === "english" ? <EnglishWords /> : <ChineseWords />}
    </div>
  );
}

export default App;
