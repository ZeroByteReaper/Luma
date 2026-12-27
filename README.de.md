<p align="center">
  <img src="docs/images/luma.png" width="74" height="74" alt="">
</p>

<h1 align="center">Luma</h1>

<p align="center">
  <strong>Mit Luma lassen sich die Kacheln im Startmenü von Windows 11 wieder frei anordnen.</strong><br>
  Finde Apps per Pinyin und platziere deine wichtigsten Werkzeuge dort, wo du sie brauchst.
</p>

<p align="center">
  <img src="docs/badges/version.svg" alt="version v0.14.1">
  <img src="docs/badges/windows.svg" alt="Windows 11 x64">
  <img src="docs/badges/rust.svg" alt="built with Rust">
  <img src="docs/badges/render.svg" alt="UI Direct2D">
  <img src="docs/badges/size.svg" alt="exe 2.99 MiB">
  <a href="LICENSE"><img src="docs/badges/license.svg" alt="license AGPL-3.0-only"></a>
</p>

<p align="center">
  <a href="README.en.md">English</a> ·
  <a href="README.md">简体中文</a> ·
  <a href="README.zh-TW.md">繁體中文</a> ·
  <a href="README.ja.md">日本語</a> ·
  <strong>Deutsch</strong> ·
  <a href="README.es.md">Español</a> ·
  <a href="README.pt-BR.md">Português (Brasil)</a> ·
  <a href="README.ru.md">Русский</a> ·
  <a href="README.fr.md">Français</a> ·
  <a href="README.ko.md">한국어</a>
</p>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/images/menu-dark.gif">
    <img src="docs/images/menu-light.gif" width="860" alt="Links im Startmenü von Luma stehen die zuletzt hinzugefügten Apps und die alphabetische App-Liste. Rechts sind die Uhr und vier Gruppen mit unterschiedlich großen Kacheln zu sehen.">
  </picture>
</p>

<p align="center">
  <a href="#schnellstart">Schnellstart</a> ·
  <a href="#funktionen-im-überblick">Funktionen im Überblick</a> ·
  <a href="#häufige-fragen">Häufige Fragen</a> ·
  <a href="#aus-dem-quellcode-kompilieren">Aus dem Quellcode kompilieren</a> ·
  <a href="docs/guide.md">Handbuch (vereinfachtes Chinesisch)</a>
</p>

## Schnellstart

Entpacke die portable Version für Windows x64 aus `Luma-0.14.1-win64.zip`. Lass `luma-start.exe` und `Luma.ico` im selben Ordner und starte `luma-start.exe` mit einem Doppelklick. Du kannst Luma auch [aus dem Quellcode kompilieren](#aus-dem-quellcode-kompilieren).

Die Oberfläche ist auf vereinfachtem Chinesisch. Wähle beim ersten Start unter **启动设置** (Starteinstellungen), wie du Luma öffnen möchtest. Klicke dann auf **开始使用** (Loslegen). Behalte zum Ausprobieren das Windows-Startmenü bei. Wenn der Rechner als `计算器` aufgeführt ist, kannst du ihn mit `jsq` und <kbd>Enter</kbd> öffnen.

| Starteinstellung | Luma ein- oder ausblenden | Klick auf die Startschaltfläche |
| --- | --- | --- |
| Windows-Startmenü beibehalten (Standard bei Neuinstallation) | <kbd>Strg</kbd> + <kbd>Win</kbd> | Öffnet das Windows-Startmenü |
| Windows-Startmenü ersetzen | <kbd>Win</kbd> oder <kbd>Strg</kbd> + <kbd>Esc</kbd> | Blendet Luma ein oder aus |

**Wenn Luma das Startmenü ersetzt, genügt <kbd>Win</kbd>.** Dann öffnet <kbd>Strg</kbd> + <kbd>Win</kbd> Luma nicht mehr. Über das Zahnrad oben rechts und **启动设置与使用指南** (Starteinstellungen und Anleitung) kannst du die Einstellung ändern. Mit **退出 Luma** (Luma beenden) ist das Windows-Startmenü sofort wieder verfügbar.

## Warum Luma

- **Jede Kachel hat ihren Platz.** Stelle Terminal und Editor nebeneinander, gib der Uhr eine breite Kachel und lass Platz für dein nächstes Werkzeug. Beim nächsten Öffnen findest du alles an derselben Stelle.
- **Tippe den Namen einer App ein.** Den chinesischen Rechner findest du mit `计算器`, `jisuanqi`, `jsq` oder `calc`. Neue Apps stehen unter **最近添加** (Zuletzt hinzugefügt). Mit **A–Z** springst du zum gewünschten Buchstaben.
- **Ein Suchfeld für Apps und Dateien.** Enter öffnet die ausgewählte App. Mit <kbd>Strg</kbd> + <kbd>Enter</kbd> übergibst du einen Dateinamen an [Arke](https://github.com/Koimsurai/Arke). Luma nutzt den vorhandenen Dateiindex von Arke.
- **Luma gibt Grafikressourcen automatisch frei.** Die Programmdatei ist rund 3 MiB groß. Luma zeichnet die Oberfläche in Rust mit Direct2D und DirectWrite und benötigt dafür kein WebView2. Den Glaseffekt, den Lichtschein am Mauszeiger und das elastische Verschieben kannst du einzeln abschalten.
- **Wichtige Ordner erreichst du über die untere Leiste.** Ein Klick öffnet Desktop, Downloads, Dokumente oder Bilder. Im Ein/Aus-Menü kannst du den PC sperren, in den Ruhezustand versetzen, herunterfahren oder neu starten.

## Funktionen im Überblick

<table>
  <tr>
    <td width="50%" valign="top">
      <img src="docs/images/search.gif" width="100%" alt="Die Eingabe jsq findet den Rechner, anschließend startet Strg + Enter eine Suche nach 报告.pdf"><br>
      <strong>Apps per Pinyin und Dateien nach Namen suchen</strong><br>
      Schon die Pinyin-Anfangsbuchstaben filtern die App-Liste. Klicke für die Dateisuche auf „Arke 搜文件“. Das Ergebnis erscheint in Arke.
    </td>
    <td width="50%" valign="top">
      <img src="docs/images/tiles.gif" width="100%" alt="Beim Verschieben der Explorer-Kachel gleitet die Kachel für Einstellungen zur Seite"><br>
      <strong>Kacheln machen Platz</strong><br>
      Ziehe eine App von links in eine Gruppe. Per Rechtsklick wählst du Klein, Mittel, Breit oder Groß. Loslassen speichert die Position, Esc bricht ab.
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <img src="docs/images/glass.gif" width="100%" alt="Die Berglandschaft hinter der Glasfläche ändert sich beim Verstellen der beiden Regler"><br>
      <strong>Glaseffekt anpassen</strong><br>
      Regle Transparenz und Unschärfe des Hintergrunds getrennt. Das Menü übernimmt das helle oder dunkle Design von Windows.
    </td>
    <td width="50%" valign="top">
      <img src="docs/images/keys.gif" width="100%" alt="Zuerst werden Strg und Win zusammen gedrückt, nach dem Ersetzen des Startmenüs nur noch Win"><br>
      <strong>Tastenkombination wählen</strong><br>
      Probiere zuerst Strg + Win aus. Später kannst du Luma auch über die Startschaltfläche öffnen. Den Autostart bei der Anmeldung stellst du separat ein.
    </td>
  </tr>
</table>

Die Animationen stammen aus der Einführung von Luma. Über das Zahnrad und **启动设置与使用指南 → 认识 Luma** (Starteinstellungen und Anleitung → Luma kennenlernen) kannst du sie erneut ansehen.

### Dateien mit Arke suchen

1. Installiere den [Dateimanager Arke](https://github.com/Koimsurai/Arke) und öffne die Sucheinstellungen. Diese Anleitung bezieht sich auf Arke 0.15.1.
2. Aktiviere die Suche auf dem gesamten PC und wähle mindestens ein fest eingebautes lokales Laufwerk aus.
3. Gib in Luma einen Dateinamen oder Suchbegriff wie `报告.pdf` ein und drücke <kbd>Strg</kbd> + <kbd>Enter</kbd>.

Erst wenn du eine Dateisuche abschickst, übergibt Luma den Suchbegriff an die [Befehlszeilenschnittstelle von Arke](https://github.com/Koimsurai/Arke/blob/v0.15.1/docs/integration.md). Arke verwaltet den Dateiindex und zeigt die Ergebnisse an. Die App-Suche funktioniert auch ohne Arke.

## Häufige Fragen

<details>
<summary><strong>Wie stelle ich das Windows-Startmenü wieder her oder beende Luma?</strong></summary>

Wähle unter **启动设置与使用指南** die Option **保留 Windows 开始菜单** (Windows-Startmenü beibehalten) und klicke auf **开始使用**. Soll Luma auch bei der nächsten Anmeldung geschlossen bleiben, schalte zuerst **开机自启动** (Autostart) aus und speichere die Einstellung. Wähle dann im Zahnradmenü **退出 Luma**.

Falls die Tastenkombination nicht reagiert, öffne das Menü durch erneutes Ausführen von `luma-start.exe` oder beende Luma im Programmordner mit `.\luma-start.exe --quit`.

</details>

<details>
<summary><strong>Warum fehlt eine gerade installierte App?</strong></summary>

Luma überwacht Änderungen an den Verknüpfungen im Startmenü und an Windows-App-Paketen. Sobald Windows die App registriert hat, aktualisiert sich die Liste automatisch. Über **刷新应用列表** (App-Liste aktualisieren) im Zahnradmenü kannst du die Liste auch selbst aktualisieren. Portable Programme ohne Startmenüeintrag erscheinen unter Umständen nicht.

</details>

<details>
<summary><strong>Warum fehlt die Schaltfläche „Arke 搜文件“?</strong></summary>

Prüfe in Arke, ob die Suche auf dem gesamten PC aktiv und mindestens ein Laufwerk ausgewählt ist. Leere das Suchfeld in Luma und gib den Suchbegriff erneut ein. Luma prüft die Installationseinträge und Standardordner von Arke. Eine portable Version an einem anderen Speicherort wird unter Umständen nicht erkannt.

</details>

<details>
<summary><strong>Warum bleibt Luma nach dem Ausblenden im Task-Manager sichtbar?</strong></summary>

Luma wartet im Hintergrund auf den Tastendruck und hält den App-Index und die ursprünglichen Symbole im Speicher. Bleibt das Menü 3 Sekunden ausgeblendet, gibt Luma große Bitmaps frei. Nach 15 Sekunden folgen die zwischengespeicherten Textlayouts und die Glasebenen. Öffnest du das Menü vorher wieder, kann Luma diese Ressourcen erneut verwenden.

</details>

<details>
<summary><strong>Wo speichert Luma die Anordnung und die Einstellungen?</strong></summary>

Gib `%LOCALAPPDATA%\LumaStart` in die Adressleiste des Explorers ein. Kopiere `layout-v2.json`, um deine Kachelanordnung zu sichern. Im selben Ordner liegen separate Dateien für das Erscheinungsbild, die gewählte Startoption und die zuletzt hinzugefügten Apps. Windows verwaltet den Autostart für dein Benutzerkonto.

</details>

## Aus dem Quellcode kompilieren

Installiere unter Windows 11 x64 die stabile Rust-Version mit der MSVC-Toolchain sowie die Visual Studio C++ Build Tools. Führe die folgenden Befehle in PowerShell im Stammordner des Projekts aus.

```powershell
cargo test --release --locked
cargo build --release --locked
Copy-Item .\Luma.ico .\target\release\
.\target\release\luma-start.exe --guide
```

## Dokumentation und Feedback

<a href="docs/images/menu-light.png">Helles Design</a> · <a href="docs/images/menu-dark.png">Dunkles Design</a>

[Handbuch (vereinfachtes Chinesisch)](docs/guide.md) · [Kompatibilität und Diagnose (vereinfachtes Chinesisch)](docs/guide.md#兼容性与诊断) · [Lizenzhinweise zu Drittanbietern](THIRD-PARTY.txt)

[Mitwirken](CONTRIBUTING.md) · [Verhaltenskodex](CODE_OF_CONDUCT.md) · [Sicherheitsprobleme melden](SECURITY.md)

Nenne bei einer Fehlermeldung die Versionen von Luma und Windows, wie du das Menü öffnest und mit welchen Schritten sich der Fehler reproduzieren lässt. Bei Darstellungsproblemen helfen auch die Bildschirm-Skalierung und die aktivierten visuellen Effekte. Prüfe Screenshots und Diagnoseprotokolle vor dem Teilen auf persönliche Daten.

## Star history

Sobald das Repository öffentlich ist, zeigt ein Diagramm hier die Entwicklung der GitHub-Sterne.

## Lizenz

Luma steht unter der [GNU Affero General Public License, ausschließlich Version 3](LICENSE) (`AGPL-3.0-only`).
