// SPDX-FileCopyrightText: 2025-2026 Chewing Project Authors
//
// SPDX-License-Identifier: GPL-3.0-or-later

import { Button, Link, makeStyles, Title3 } from "@fluentui/react-components";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { openUrl } from "@tauri-apps/plugin-opener";
import version from "./version";

const useStyles = makeStyles({
  root: {
    overflow: "hidden",
    margin: "20px",
  },
  row: {
    margin: "16px",
    display: "flex",
    flexDirection: "row",
  },
  column: {
    display: "flex",
    flexDirection: "column",
  },
  logo: {
    margin: 0,
    marginRight: "16px",
  },
  action: {
    position: "absolute",
    bottom: "16px",
    right: "16px",
    display: "flex",
    flexDirection: "row",
    gap: "3px",
  },
});

function About() {
  const styles = useStyles();

  return (
    <div className={styles.root}>
      <Title3>露娜輸入法詞庫</Title3>
      <p>
        版本：{version.productVersion}
        <br />
        發行日期：{version.buildDate}
        <br />
        版權所有© 2024-2026 新酷音開發團隊及 GitHub 貢獻者。
      </p>
      <p>管理露娜輸入法的英文字與中文詞。修改自新酷音詞庫管理程式。</p>
      <p>
        採用 GNU 通用公眾授權條款第 3.0 版或更新版本授權 (GPL-3.0-or-later)。
      </p>
      <p>
        授權詳情，請參閱{" "}
        <Link
          href="#about"
          onClick={() => openUrl("https://www.gnu.org/licenses/gpl-3.0.html")}
        >
          https://www.gnu.org/licenses/gpl-3.0.html
        </Link>{" "}
        網站。
      </p>
      <p>
        原始專案位於{" "}
        <Link
          href="#about"
          onClick={() =>
            openUrl("https://codeberg.org/chewing/windows-chewing-tsf")
          }
        >
          https://codeberg.org/chewing/windows-chewing-tsf
        </Link>
        。
      </p>
      <div className={styles.action}>
        <Button onClick={() => getCurrentWindow().hide()}>確定</Button>
      </div>
    </div>
  );
}

export default About;
