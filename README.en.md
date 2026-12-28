<p align="center">
  <img src="docs/images/luma.png" width="74" height="74" alt="">
</p>

<h1 align="center">Luma</h1>

<p align="center">
  <strong>Bring customizable Start menu tiles back to Windows 11.</strong><br>
  Find apps by typing pinyin and keep your favorite tools right where you want them.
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
  <strong>English</strong> ·
  <a href="README.md">简体中文</a> ·
  <a href="README.zh-TW.md">繁體中文</a> ·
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
    <img src="docs/images/menu-light.gif" width="860" alt="Luma unfolds from the Start button. A soft glow follows the pointer, then the menu folds back into Start.">
  </picture>
</p>

<p align="center">
  <a href="#quick-start">Quick start</a> ·
  <a href="#features-in-action">Features in action</a> ·
  <a href="#frequently-asked-questions">Frequently asked questions</a> ·
  <a href="#build-from-source">Build from source</a> ·
  <a href="docs/guide.md">User guide (Simplified Chinese)</a>
</p>

## Quick start

**[Download Luma.exe · Windows 11 x64](https://github.com/ZeroByteReaper/Luma/releases/download/v0.16.1/Luma.exe)**

Double-click `Luma.exe` to run Luma. The app icon is built in. No installation or extra files are needed. You can also [build from source](#build-from-source).

Luma supports the 10 languages listed above. The default, **Use system language**, follows your Windows display language and falls back to English. Use the globe at the top of the guide to switch languages. The change takes effect immediately and is saved separately from startup settings. Preview mode skips saving.

On first launch, choose how to open Luma under **Startup**, then click **Get started**. Try keeping the Windows Start menu first. Type an app name and press <kbd>Enter</kbd> to open it.

| Startup setting | Open or hide Luma | Clicking Start on the taskbar |
| --- | --- | --- |
| Keep the Windows Start menu (default on a fresh install) | <kbd>Ctrl</kbd> + <kbd>Win</kbd> | Opens the Windows Start menu |
| Replace the Start menu | <kbd>Win</kbd> or <kbd>Ctrl</kbd> + <kbd>Esc</kbd> | Opens or hides Luma |

**Once you replace the Start menu, press <kbd>Win</kbd> alone.** In this mode, <kbd>Ctrl</kbd> + <kbd>Win</kbd> no longer opens Luma. To change the language or switch back to Windows Start, click the gear at the top right and choose **Language, startup and guide**. Choosing **Quit Luma** also restores the Windows Start menu immediately.

## Why Luma

- **Put each tile where you’ll remember it.** Group your terminal and editor, give the clock a wide tile and leave room for your next favorite tool. Your layout stays in place between visits.
- **Start typing to find an app.** Try `Calculator` or `calc`. You can also use pinyin (`jisuanqi`) or initials (`jsq`). Look under **Recently added** for new apps or click **A–Z** to jump to a letter.
- **Search apps and files from one box.** Press Enter to open the selected app or <kbd>Ctrl</kbd> + <kbd>Enter</kbd> to send a file name to [Arke](https://github.com/Koimsurai/Arke). Luma uses Arke’s existing file index.
- **The menu opens from the Start button and folds back into it.** The Genie animation follows the Start button on the current display. Turn it off under **Visual effects**. Luma skips it when Windows animations are off.
- **Reclaim graphics memory when the menu is hidden.** Luma draws the interface in Rust using Direct2D and DirectWrite, with no WebView2 dependency. You can turn off Liquid Glass, pointer glow and elastic dragging individually.
- **Reach everyday folders from the bottom bar.** Open Desktop, Downloads, Documents or Pictures in one click. The power menu includes Lock, Hibernate, Shut down and Restart.

## Features in action

<table>
  <tr>
    <td width="50%" valign="top">
      <img src="docs/images/search.gif" width="100%" alt="Typing jsq finds Calculator, then Ctrl + Enter searches for 报告.pdf"><br>
      <strong>Search with pinyin or a file name</strong><br>
      Type pinyin initials to filter apps. To find a file, click “Search in Arke” to see results in Arke.
    </td>
    <td width="50%" valign="top">
      <img src="docs/images/tiles.gif" width="100%" alt="The Settings tile slides aside as the File Explorer tile moves"><br>
      <strong>Tiles move out of your way</strong><br>
      Drag an app from the left into a group. Right-click for small, medium, wide or large tiles. Release to save or press Esc to cancel.
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <img src="docs/images/glass.gif" width="100%" alt="The mountain scene changes as the transparency and blur sliders move"><br>
      <strong>Tune the glass effect</strong><br>
      Adjust background transparency and blur with separate sliders. The menu follows the Windows light or dark theme.
    </td>
    <td width="50%" valign="top">
      <img src="docs/images/keys.gif" width="100%" alt="Ctrl and Win pressed together in the default mode, then Win alone in replacement mode"><br>
      <strong>Choose how to open Luma</strong><br>
      Try Ctrl + Win before deciding whether to use Luma for the Start button. You can set launch at sign-in separately.
    </td>
  </tr>
  <tr>
    <td width="50%" valign="middle">
      <img src="docs/images/genie.gif" width="100%" alt="Luma expands from the Start button and curves back into it as it closes">
    </td>
    <td width="50%" valign="middle">
      <strong>Genie animation</strong><br>
      Whether Start is on the left or centered, the menu expands from the button. Launch an app or dismiss the menu to see it fold back along a curve. Use the slider to preview any speed from 0.5× to 2.0× instantly. The default speed is 0.6×.<br><br>
      <strong>Preview and speed</strong> · Meet Luma → Genie animation<br>
      <strong>On or off</strong> · Gear → Visual effects → Genie animation
    </td>
  </tr>
</table>

These animations come from Luma’s built-in tour. To replay them, open the gear menu and choose **Language, startup and guide → Meet Luma**.

### Find files with Arke

1. Install the [Arke file manager](https://github.com/Koimsurai/Arke) and open its search settings. These steps apply to Arke 0.15.1.
2. Enable whole-PC search and select at least one local fixed drive to include.
3. In Luma, type a file name or keyword such as `报告.pdf` and press <kbd>Ctrl</kbd> + <kbd>Enter</kbd>.

Luma passes your query to [Arke’s command-line interface](https://github.com/Koimsurai/Arke/blob/v0.15.1/docs/integration.md) only when you submit a file search. Arke manages the file index and displays the results. App search works without Arke.

## Frequently asked questions

<details>
<summary><strong>How do I switch back if I can’t read the menu?</strong></summary>

Open PowerShell in the Luma folder and run `.\Luma.exe --guide`. Click the globe beside Luma at the top left and choose **English**. The first item in the list restores **Use system language**.

Windows supplies app names. Luma translates the default tile group titles and keeps any names you’ve chosen.

<img src="docs/images/language-menu.png" width="720" alt="The globe beside Luma opens the language list. The first option follows Windows.">

</details>

<details>
<summary><strong>How do I check for Luma updates or turn off reminders?</strong></summary>

Open the gear menu and check for updates next to the version number at the bottom. A red dot on the gear signals a new stable release. Read the release notes, then choose a reminder in 24 hours or skip this version until a newer one arrives. A manual check can still find a skipped release.

Automatic checks are on by default. Luma checks [GitHub Releases](https://github.com/ZeroByteReaper/Luma/releases) in the background 30 seconds after startup and every 24 hours after that. Failed background checks stay silent. To opt out, turn off automatic checks under **Startup** in the guide and click **Get started** to save.

Luma opens the GitHub release page only when you click its button. It never downloads or installs updates automatically. Checks send no local files, app lists or search queries. Preview and diagnostic modes skip GitHub requests. Luma caches update status in `updates-v1.json`.

</details>

<details>
<summary><strong>How do I restore the Windows Start menu or quit Luma?</strong></summary>

Under **Language, startup and guide**, choose **Keep the Windows Start menu**, then click **Get started**. To keep Luma from running the next time you sign in, turn off **Start with Windows** and save before choosing **Quit Luma** from the gear menu.

If the shortcut stops responding, run `Luma.exe` again to open the menu or run `.\Luma.exe --quit` from its folder to quit.

</details>

<details>
<summary><strong>Why is a newly installed app missing?</strong></summary>

Luma monitors Start menu shortcuts and Windows app packages. The list updates automatically once Windows registers the app. You can also choose **Refresh app list** from the gear menu. Portable apps without a Start menu entry may not appear.

</details>

<details>
<summary><strong>Why can’t I see the “Search in Arke” button?</strong></summary>

Check that whole-PC search is on and at least one drive is selected in Arke. Clear Luma’s search box and type your query again. Luma checks Arke’s installation records and default folders. It may miss a portable copy in a custom location.

</details>

<details>
<summary><strong>Why does Luma stay in Task Manager after I hide the menu?</strong></summary>

Luma listens for its shortcut in the background and keeps the app index and original icons in memory. After the menu has been hidden for 3 seconds, Luma releases large bitmaps. At 15 seconds it also releases cached text layouts and glass layers. Reopening the menu sooner lets it reuse those resources.

</details>

<details>
<summary><strong>Where does Luma store my layout and settings?</strong></summary>

Enter `%LOCALAPPDATA%\LumaStart` in the File Explorer address bar. Copy `layout-v2.json` to back up your tiles. Separate files in the same folder store your language, appearance, shortcut mode and recently added apps. Windows manages automatic startup for your user account.

</details>

## Build from source

On Windows 11 x64, install stable Rust with the MSVC toolchain and Visual Studio C++ Build Tools with the Windows SDK. Run the following commands in PowerShell from the project root.

```powershell
cargo test --release --locked
cargo build --release --locked
.\target\release\Luma.exe --guide
```

## Documentation and feedback

<a href="docs/images/menu-light.png">Light mode</a> · <a href="docs/images/menu-dark.png">Dark mode</a>

[User guide (Simplified Chinese)](docs/guide.md) · [Compatibility and diagnostics (Simplified Chinese)](docs/guide.md#兼容性与诊断) · [Third-party notices](THIRD-PARTY.txt)

[Contributing](CONTRIBUTING.md) · [Code of conduct](CODE_OF_CONDUCT.md) · [Security reporting](SECURITY.md)

When reporting an issue, include your Luma and Windows versions, how you open the menu and the steps to reproduce the problem. For display issues, include your display scaling and enabled visual effects. Check screenshots and diagnostic logs for personal information before sharing them.

## Star history

[![Luma Star History](https://api.star-history.com/svg?repos=ZeroByteReaper/Luma&type=Date)](https://www.star-history.com/#ZeroByteReaper/Luma&Date)

## License

Luma is licensed under the [GNU Affero General Public License, version 3 only](LICENSE) (`AGPL-3.0-only`).
