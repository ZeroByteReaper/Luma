<p align="center">
  <img src="docs/images/luma.png" width="74" height="74" alt="">
</p>

<h1 align="center">Luma</h1>

<p align="center">
  <strong>在 Windows 11 上，找回能自由排列動態磚的「開始」功能表。</strong><br>
  用拼音找應用程式，把常用工具排在最順手的位置。
</p>

<p align="center">
  <img src="docs/badges/version.svg" alt="version v0.16.1">
  <img src="docs/badges/windows.svg" alt="Windows 11 x64">
  <img src="docs/badges/rust.svg" alt="built with Rust">
  <img src="docs/badges/render.svg" alt="UI Direct2D">
  <img src="docs/badges/size.svg" alt="exe 3.61 MiB">
  <a href="LICENSE"><img src="docs/badges/license.svg" alt="license AGPL-3.0-only"></a>
</p>

<p align="center">
  <a href="README.en.md">English</a> ·
  <a href="README.md">简体中文</a> ·
  <strong>繁體中文</strong> ·
  <a href="README.ja.md">日本語</a> ·
  <a href="README.de.md">Deutsch</a> ·
  <a href="README.es.md">Español</a> ·
  <a href="README.pt-BR.md">Português (Brasil)</a> ·
  <a href="README.ru.md">Русский</a> ·
  <a href="README.fr.md">Français</a> ·
  <a href="README.ko.md">한국어</a>
</p>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/images/menu-dark.gif">
    <img src="docs/images/menu-light.gif" width="860" alt="Luma 功能表從開始按鈕沿曲線展開，光暈隨游標移動，接著功能表收回按鈕處。">
  </picture>
</p>

<p align="center">
  <a href="#快速入門">快速入門</a> ·
  <a href="#功能示範">功能示範</a> ·
  <a href="#常見問題">常見問題</a> ·
  <a href="#從原始碼建置">從原始碼建置</a> ·
  <a href="docs/guide.md">使用手冊（簡體中文）</a>
</p>

## 快速入門

**[下載 Luma.exe · Windows 11 x64](https://github.com/ZeroByteReaper/Luma/releases/download/v0.16.1/Luma.exe)**

按兩下下載的 `Luma.exe` 即可執行。圖示已內建，無須安裝或下載其他檔案。你也可以[從原始碼建置](#從原始碼建置)。

Luma 支援上方列出的 10 種語言，預設選取「跟隨系統」。若 Windows 顯示語言不在其中，介面會使用英文。點選引導頁頂端的地球圖示即可切換，選擇立即生效並單獨儲存，不必變更啟動設定。預覽模式不會儲存選擇。

第一次開啟時，在「啟動設定」選擇開啟方式，再按「開始使用」。建議先保留系統的「開始」功能表，輸入應用程式名稱，再按 <kbd>Enter</kbd> 開啟。

| 啟動設定 | 開啟或收合 Luma | 按一下工作列的「開始」按鈕 |
| --- | --- | --- |
| 保留 Windows 開始功能表（全新安裝時的預設值） | <kbd>Ctrl</kbd> + <kbd>Win</kbd> | 開啟系統功能表 |
| 取代原有的開始功能表 | <kbd>Win</kbd> 或 <kbd>Ctrl</kbd> + <kbd>Esc</kbd> | 開啟或收合 Luma |

**選擇取代後，單按 <kbd>Win</kbd> 即可。** 此時 <kbd>Ctrl</kbd> + <kbd>Win</kbd> 不再開啟 Luma。若要切換語言或改回系統功能表，按右上角的齒輪，選擇「語言、啟動設定與使用指南」。選擇「結束 Luma」也會立即恢復系統功能表。

## 為什麼選擇 Luma

- **記得位置，就點動態磚。** 把終端機和編輯器放在一起，將時鐘設為寬磚，再預留一格給下一款常用工具。下次開啟時，每一塊磚都還在原位。
- **記得名稱，就直接輸入。** 輸入 `小算盤` 或 `calc` 就能找到小算盤。剛安裝的程式會顯示在「最近新增」，也能點選「A–Z」跳到指定的字母。
- **用同一個搜尋框找程式和檔案。** 按 <kbd>Enter</kbd> 開啟選取的程式，按 <kbd>Ctrl</kbd> + <kbd>Enter</kbd> 將檔名交給 [Arke](https://github.com/Koimsurai/Arke)。Luma 無須另外建立檔案索引。
- **功能表從開始按鈕展開。** 收合功能表時，「神燈動畫」會讓功能表沿著曲線回到目前螢幕的開始按鈕。可在「視覺效果」中單獨關閉。若 Windows 已關閉動畫，Luma 會自動略過此效果。
- **收合後自動釋放繪圖資源。** 介面使用 Rust、Direct2D 和 DirectWrite 繪製，無須 WebView2。液態玻璃、游標靠近時的光暈和彈性拖曳都能個別關閉。
- **常用功能就在底部。** 一鍵開啟桌面、下載、文件或圖片資料夾。電源選單提供鎖定、休眠、關機和重新啟動。

## 功能示範

<table>
  <tr>
    <td width="50%" valign="top">
      <img src="docs/images/search.gif" width="100%" alt="輸入 jsq 找到計算機，再輸入报告.pdf 並按 Ctrl + Enter 搜尋檔案"><br>
      <strong>拼音搜尋與檔案搜尋</strong><br>
      輸入拼音首字母即可篩選程式。要找檔案時，點選「用 Arke 搜尋檔案」就能在 Arke 查看結果。
    </td>
    <td width="50%" valign="top">
      <img src="docs/images/tiles.gif" width="100%" alt="拖曳檔案總管的動態磚，旁邊的設定磚滑到空位"><br>
      <strong>拖曳時，相鄰的磚會自動讓位</strong><br>
      從左側把程式拖進群組，按右鍵可選小、中、寬、大四種尺寸。放開滑鼠即儲存，按 Esc 取消。
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <img src="docs/images/glass.gif" width="100%" alt="調整透明度和模糊程度，玻璃後方的山景隨之改變"><br>
      <strong>調出適合桌面的玻璃效果</strong><br>
      用兩個滑桿分別控制背景透明度和模糊程度。功能表會跟著 Windows 切換淺色或深色主題。
    </td>
    <td width="50%" valign="top">
      <img src="docs/images/keys.gif" width="100%" alt="保留系統功能表時按 Ctrl 加 Win，取代後單按 Win"><br>
      <strong>選擇慣用的快速鍵</strong><br>
      先用 Ctrl + Win 試試看，再決定是否讓「開始」按鈕開啟 Luma。登入時自動啟動可另行設定。
    </td>
  </tr>
  <tr>
    <td width="50%" valign="middle">
      <img src="docs/images/genie.gif" width="100%" alt="Luma 從工作列的開始按鈕展開，關閉時沿著曲線收回原處">
    </td>
    <td width="50%" valign="middle">
      <strong>神燈動畫</strong><br>
      無論開始按鈕靠左還是置中，功能表都會從按鈕所在的位置展開。開啟應用程式或收起功能表時，功能表會沿著曲線回到按鈕處。拖曳滑桿可在 0.5× 到 2.0× 之間調整速度，預覽會立即以新速度重播。預設速度為 0.6×。<br><br>
      <strong>預覽與調速</strong> · 認識 Luma → 神燈動畫<br>
      <strong>開關</strong> · 齒輪 → 視覺效果 → 神燈動畫
    </td>
  </tr>
</table>

以上動畫來自 Luma 的使用指南。隨時都能從齒輪選單進入「語言、啟動設定與使用指南 → 認識 Luma」重看。

### 用 Arke 搜尋檔案

1. 安裝 [Arke 檔案管理員](https://github.com/Koimsurai/Arke)，進入「設定 → 搜尋」。下列選項以 Arke 0.15.1 的簡體中文介面為例。
2. 開啟「搜索整台电脑」，在「要搜索的驱动器」下勾選至少一個本機固定式磁碟。
3. 在 Luma 輸入檔名或關鍵字，例如 `报告.pdf`，再按 <kbd>Ctrl</kbd> + <kbd>Enter</kbd>。

只有在你主動送出檔案搜尋時，Luma 才會透過 [Arke 的命令列介面](https://github.com/Koimsurai/Arke/blob/v0.15.1/docs/integration.md) 傳送關鍵字。檔案索引和搜尋結果由 Arke 管理。即使沒有安裝 Arke，也能照常搜尋應用程式。

## 常見問題

<details>
<summary><strong>選錯語言，看不懂選單時怎麼辦？</strong></summary>

在 Luma 所在的資料夾開啟 PowerShell，執行 `.\Luma.exe --guide`。按一下導覽頁左上方 Luma 旁的地球圖示，選取「繁體中文」。選取清單第一項即可恢復「跟隨系統」。

應用程式名稱由 Windows 提供。切換語言會更新預設群組標題，並保留你為群組取的名稱。

<img src="docs/images/language-menu.png" width="720" alt="導覽頁頂端的語言選單，第一項是跟隨系統">

</details>

<details>
<summary><strong>如何檢查 Luma 更新或關閉提醒？</strong></summary>

打開右上角齒輪選單，在底部版本號旁手動檢查。齒輪上的紅點表示有新的正式版。查看更新說明後，可選擇 24 小時後再提醒，或略過此版本，等下一版推出。手動檢查仍可找到略過的版本。

自動檢查預設開啟。Luma 啟動 30 秒後會在背景檢查 [GitHub Releases](https://github.com/ZeroByteReaper/Luma/releases)，之後每 24 小時檢查一次。檢查失敗時不會跳出通知。若要停用，請在導覽頁的「啟動設定」關閉自動檢查，再按「開始使用」儲存。

只有按下發行頁面按鈕才會開啟 GitHub，Luma 不會自動下載或安裝。檢查時不會傳送本機檔案、應用程式清單或搜尋內容。預覽和診斷模式不會連線至 GitHub。更新狀態快取存放在 `updates-v1.json`。

</details>

<details>
<summary><strong>如何恢復原有的「開始」功能表，或結束 Luma？</strong></summary>

在「語言、啟動設定與使用指南」中選取「保留 Windows 開始功能表」，再按「開始使用」。如果下次登入時也不想執行 Luma，請先關閉「開機時自動啟動」並儲存，再從齒輪選單選擇「結束 Luma」。

若快速鍵沒有反應，可以重新執行 `Luma.exe` 開啟功能表，或在程式所在的資料夾執行 `.\Luma.exe --quit`。

</details>

<details>
<summary><strong>為什麼剛安裝的程式還沒出現？</strong></summary>

Luma 會監控「開始」功能表的捷徑和 Windows 應用程式套件的變動。Windows 完成註冊後，清單就會自動更新。你也可以在齒輪選單中選擇「重新整理應用程式清單」。未在「開始」功能表註冊的免安裝程式可能不會出現。

</details>

<details>
<summary><strong>為什麼看不到「用 Arke 搜尋檔案」按鈕？</strong></summary>

確認 Arke 已開啟全機搜尋並選取磁碟，再清空 Luma 的搜尋框，重新輸入關鍵字。Luma 會檢查 Arke 的安裝記錄和預設資料夾，可能找不到放在自訂路徑的免安裝版。

</details>

<details>
<summary><strong>收合功能表後，為什麼工作管理員裡還有 Luma？</strong></summary>

Luma 會在背景等候快速鍵，並保留程式索引和原始圖示。持續收合滿 3 秒後會釋放大型點陣圖，滿 15 秒後再釋放文字排版快取和玻璃圖層。短時間內重新開啟時，就能沿用現有資源。

</details>

<details>
<summary><strong>版面配置和設定存在哪裡？</strong></summary>

在檔案總管的網址列輸入 `%LOCALAPPDATA%\LumaStart`。若要備份動態磚配置，請複製 `layout-v2.json`。介面語言、外觀、開啟方式和最近新增的記錄也分別存放在這個資料夾。登入時自動啟動的設定由目前使用者的 Windows 啟動項目管理。

</details>

## 從原始碼建置

在 Windows 11 x64 上安裝 Rust 穩定版（MSVC）與 Visual Studio C++ Build Tools（含 Windows SDK），然後在專案根目錄執行以下 PowerShell 命令。

```powershell
cargo test --release --locked
cargo build --release --locked
.\target\release\Luma.exe --guide
```

## 文件與意見回饋

<a href="docs/images/menu-light.png">淺色介面</a> · <a href="docs/images/menu-dark.png">深色介面</a>

[使用手冊（簡體中文）](docs/guide.md) · [相容性與診斷](docs/guide.md#兼容性与诊断) · [第三方授權聲明](THIRD-PARTY.txt)

[貢獻指南](CONTRIBUTING.md) · [社群行為準則](CODE_OF_CONDUCT.md) · [安全性回報](SECURITY.md)

回報問題時，請附上 Luma 版本、Windows 版本、開啟方式和重現步驟。若畫面顯示異常，也請說明螢幕縮放比例和已開啟的視覺效果。分享螢幕擷取畫面或診斷記錄前，請先檢查是否包含個人資訊。

## Star history

[![Luma Star History](https://api.star-history.com/svg?repos=ZeroByteReaper/Luma&type=Date)](https://www.star-history.com/#ZeroByteReaper/Luma&Date)

## 授權條款

Luma 採用 [GNU Affero 通用公眾授權條款第 3 版](LICENSE)（`AGPL-3.0-only`）。
