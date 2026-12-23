// SPDX-FileCopyrightText: 2025-2026 Chewing Project Authors
//
// SPDX-License-Identifier: GPL-3.0-or-later

import DictionaryExplorer, { DictionaryItem } from "./DictionaryExplorer";
import DictionaryEditor from "./DictionaryEditor";
import React from "react";

function App() {
  const [dictionary, setDictionary] = React.useState<DictionaryItem>();

  return (
    <>
      {dictionary == null && (
        <DictionaryExplorer onSelectDictionary={setDictionary} />
      )}
      {dictionary && (
        <DictionaryEditor
          dictionary={dictionary}
          onBack={() => setDictionary(undefined)}
        />
      )}
    </>
  );
}

export default App;
