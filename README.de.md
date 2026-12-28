<p align="center">
  <img src="docs/images/luma.png" width="74" height="74" alt="">
</p>

<h1 align="center">Luma</h1>

<p align="center">
  <strong>Mit Luma lassen sich die Kacheln im Startmenü von Windows 11 wieder frei anordnen.</strong><br>
  Finde Apps per Pinyin und platziere deine wichtigsten Werkzeuge dort, wo du sie brauchst.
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
    <img src="docs/images/menu-light.gif" width="860" alt="Das Luma-Menü entfaltet sich an der Startschaltfläche. Ein sanfter Lichtschein folgt dem Mauszeiger. Dann zieht sich das Menü wieder zur Schaltfläche zurück.">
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

**[Luma.exe herunterladen · Windows 11 x64](https://github.com/ZeroByteReaper/Luma/releases/download/v0.16.1/Luma.exe)**

Starte Luma mit einem Doppelklick auf `Luma.exe`. Das Programmsymbol ist in der EXE enthalten. Du brauchst weder eine Installation noch zusätzliche Dateien. Du kannst Luma auch [aus dem Quellcode kompilieren](#aus-dem-quellcode-kompilieren).

Luma unterstützt die 10 oben aufgeführten Sprachen. Die Voreinstellung **Systemsprache verwenden** übernimmt die Windows-Anzeigesprache. Ist sie nicht verfügbar, erscheint Luma auf Englisch. Über die Weltkugel oben in der Einführung wechselst du die Sprache. Die Änderung gilt sofort und wird unabhängig von den Startoptionen gespeichert. In der Vorschau wird sie nicht gespeichert.

Wähle beim ersten Start unter **Startoptionen**, wie du Luma öffnen möchtest. Klicke dann auf **Los geht’s**. Behalte zum Ausprobieren das Windows-Startmenü bei. Gib einen App-Namen ein und drücke <kbd>Enter</kbd>, um die App zu öffnen.

| Starteinstellung | Luma ein- oder ausblenden | Klick auf die Startschaltfläche |
| --- | --- | --- |
| Windows-Startmenü behalten (Standard bei Neuinstallation) | <kbd>Strg</kbd> + <kbd>Win</kbd> | Öffnet das Windows-Startmenü |
| Startmenü ersetzen | <kbd>Win</kbd> oder <kbd>Strg</kbd> + <kbd>Esc</kbd> | Blendet Luma ein oder aus |

**Wenn Luma das Startmenü ersetzt, genügt <kbd>Win</kbd>.** Dann öffnet <kbd>Strg</kbd> + <kbd>Win</kbd> Luma nicht mehr. Über das Zahnrad oben rechts und **Sprache, Start und Anleitung** kannst du die Sprache oder den Startmodus ändern. Mit **Luma beenden** ist das Windows-Startmenü sofort wieder verfügbar.

## Warum Luma

- **Jede Kachel hat ihren Platz.** Stelle Terminal und Editor nebeneinander, gib der Uhr eine breite Kachel und lass Platz für dein nächstes Werkzeug. Beim nächsten Öffnen findest du alles an derselben Stelle.
- **Tippe den Namen einer App ein.** Gib `Rechner` oder `calc` ein, um den Taschenrechner zu finden. Neue Apps stehen unter **Neu hinzugefügt**. Mit **A–Z** springst du zum gewünschten Buchstaben.
- **Ein Suchfeld für Apps und Dateien.** Enter öffnet die ausgewählte App. Mit <kbd>Strg</kbd> + <kbd>Enter</kbd> übergibst du einen Dateinamen an [Arke](https://github.com/Koimsurai/Arke). Luma nutzt den vorhandenen Dateiindex von Arke.
- **Das Menü öffnet und schließt sich an der Startschaltfläche des aktuellen Bildschirms.** Der Genie-Effekt lässt sich unter **Visuelle Effekte** abschalten. Sind Animationen in Windows deaktiviert, entfällt der Effekt automatisch.
- **Luma gibt Grafikressourcen automatisch frei.** Luma zeichnet die Oberfläche in Rust mit Direct2D und DirectWrite und benötigt dafür kein WebView2. Den Glaseffekt, den Lichtschein am Mauszeiger und das elastische Verschieben kannst du einzeln abschalten.
- **Wichtige Ordner erreichst du über die untere Leiste.** Ein Klick öffnet Desktop, Downloads, Dokumente oder Bilder. Im Ein/Aus-Menü kannst du den PC sperren, in den Ruhezustand versetzen, herunterfahren oder neu starten.

## Funktionen im Überblick

<table>
  <tr>
    <td width="50%" valign="top">
      <img src="docs/images/search.gif" width="100%" alt="Die Eingabe jsq findet den Rechner, anschließend startet Strg + Enter eine Suche nach 报告.pdf"><br>
      <strong>Apps per Pinyin und Dateien nach Namen suchen</strong><br>
      Schon die Pinyin-Anfangsbuchstaben filtern die App-Liste. Klicke für die Dateisuche auf „In Arke suchen“. Das Ergebnis erscheint in Arke.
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
  <tr>
    <td width="50%" valign="middle">
      <img src="docs/images/genie.gif" width="100%" alt="Luma öffnet sich an der Startschaltfläche und zieht sich in einem Bogen dorthin zurück">
    </td>
    <td width="50%" valign="middle">
      <strong>Genie-Effekt</strong><br>
      Ob links oder mittig, das Menü entfaltet sich an der Startschaltfläche. Wenn du eine App öffnest oder das Menü schließt, zieht es sich in einem Bogen dorthin zurück. Mit dem Regler kannst du Geschwindigkeiten von 0,5× bis 2,0× direkt ausprobieren. Voreingestellt ist 0,6×.<br><br>
      <strong>Vorschau und Tempo</strong> · Luma entdecken → Genie-Effekt<br>
      <strong>Ein- und ausschalten</strong> · Zahnrad → Visuelle Effekte → Genie-Effekt
    </td>
  </tr>
</table>

Die Animationen stammen aus der Einführung von Luma. Über das Zahnrad und **Sprache, Start und Anleitung → Luma entdecken** kannst du sie erneut ansehen.

### Dateien mit Arke suchen

1. Installiere den [Dateimanager Arke](https://github.com/Koimsurai/Arke) und öffne die Sucheinstellungen. Diese Anleitung bezieht sich auf Arke 0.15.1.
2. Aktiviere die Suche auf dem gesamten PC und wähle mindestens ein fest eingebautes lokales Laufwerk aus.
3. Gib in Luma einen Dateinamen oder Suchbegriff wie `报告.pdf` ein und drücke <kbd>Strg</kbd> + <kbd>Enter</kbd>.

Erst wenn du eine Dateisuche abschickst, übergibt Luma den Suchbegriff an die [Befehlszeilenschnittstelle von Arke](https://github.com/Koimsurai/Arke/blob/v0.15.1/docs/integration.md). Arke verwaltet den Dateiindex und zeigt die Ergebnisse an. Die App-Suche funktioniert auch ohne Arke.

## Häufige Fragen

<details>
<summary><strong>Wie wechsle ich zurück, wenn ich das Menü nicht lesen kann?</strong></summary>

Öffne PowerShell im Luma-Ordner und führe `.\Luma.exe --guide` aus. Klicke oben links neben Luma auf die Weltkugel und wähle **Deutsch**. Der erste Eintrag aktiviert wieder **Systemsprache verwenden**.

Die Namen der Apps kommen von Windows. Luma übersetzt die Standardnamen der Kachelgruppen und behält deine eigenen Gruppennamen bei.

<img src="docs/images/language-menu.png" width="720" alt="Sprachauswahl neben Luma mit der Systemsprache an erster Stelle">

</details>

<details>
<summary><strong>Wie prüfe ich Luma auf Updates oder schalte die automatische Suche aus?</strong></summary>

Öffne das Zahnradmenü und prüfe unten neben der Versionsnummer auf Updates. Ein roter Punkt am Zahnrad zeigt eine neue stabile Version an. Lies die Versionshinweise und lass dich in 24 Stunden erinnern oder überspringe diese Version bis zur nächsten. Eine manuelle Suche findet auch übersprungene Versionen.

Die automatische Suche ist standardmäßig aktiv. Luma prüft [GitHub Releases](https://github.com/ZeroByteReaper/Luma/releases) 30 Sekunden nach dem Start und danach alle 24 Stunden im Hintergrund. Bei Fehlern erscheint keine Meldung. Zum Abschalten deaktiviere die automatische Suche in der Einführung unter **Startoptionen** und speichere mit **Los geht’s**.

Die GitHub-Seite öffnet sich nur auf Klick. Luma lädt Updates weder automatisch herunter noch installiert es sie automatisch. Bei der Suche werden keine lokalen Dateien, App-Listen oder Suchanfragen übertragen. Vorschau und Diagnose greifen nicht auf GitHub zu. Der Update-Status liegt in `updates-v1.json`.

</details>

<details>
<summary><strong>Wie stelle ich das Windows-Startmenü wieder her oder beende Luma?</strong></summary>

Wähle unter **Sprache, Start und Anleitung** die Option **Windows-Startmenü behalten** und klicke auf **Los geht’s**. Soll Luma auch bei der nächsten Anmeldung geschlossen bleiben, schalte zuerst **Mit Windows starten** aus und speichere die Einstellung. Wähle dann im Zahnradmenü **Luma beenden**.

Falls die Tastenkombination nicht reagiert, öffne das Menü durch erneutes Ausführen von `Luma.exe` oder beende Luma im Programmordner mit `.\Luma.exe --quit`.

</details>

<details>
<summary><strong>Warum fehlt eine gerade installierte App?</strong></summary>

Luma überwacht Änderungen an den Verknüpfungen im Startmenü und an Windows-App-Paketen. Sobald Windows die App registriert hat, aktualisiert sich die Liste automatisch. Über **App-Liste aktualisieren** im Zahnradmenü kannst du die Liste auch selbst aktualisieren. Portable Programme ohne Startmenüeintrag erscheinen unter Umständen nicht.

</details>

<details>
<summary><strong>Warum fehlt die Schaltfläche „In Arke suchen“?</strong></summary>

Prüfe in Arke, ob die Suche auf dem gesamten PC aktiv und mindestens ein Laufwerk ausgewählt ist. Leere das Suchfeld in Luma und gib den Suchbegriff erneut ein. Luma prüft die Installationseinträge und Standardordner von Arke. Eine portable Version an einem anderen Speicherort wird unter Umständen nicht erkannt.

</details>

<details>
<summary><strong>Warum bleibt Luma nach dem Ausblenden im Task-Manager sichtbar?</strong></summary>

Luma wartet im Hintergrund auf den Tastendruck und hält den App-Index und die ursprünglichen Symbole im Speicher. Bleibt das Menü 3 Sekunden ausgeblendet, gibt Luma große Bitmaps frei. Nach 15 Sekunden folgen die zwischengespeicherten Textlayouts und die Glasebenen. Öffnest du das Menü vorher wieder, kann Luma diese Ressourcen erneut verwenden.

</details>

<details>
<summary><strong>Wo speichert Luma die Anordnung und die Einstellungen?</strong></summary>

Gib `%LOCALAPPDATA%\LumaStart` in die Adressleiste des Explorers ein. Kopiere `layout-v2.json`, um deine Kachelanordnung zu sichern. Im selben Ordner liegen separate Dateien für die Sprache, das Erscheinungsbild, die gewählte Startoption und die zuletzt hinzugefügten Apps. Windows verwaltet den Autostart für dein Benutzerkonto.

</details>

## Aus dem Quellcode kompilieren

Installiere unter Windows 11 x64 die stabile Rust-Version mit der MSVC-Toolchain sowie die Visual Studio C++ Build Tools mit dem Windows SDK. Führe die folgenden Befehle in PowerShell im Stammordner des Projekts aus.

```powershell
cargo test --release --locked
cargo build --release --locked
.\target\release\Luma.exe --guide
```

## Dokumentation und Feedback

<a href="docs/images/menu-light.png">Helles Design</a> · <a href="docs/images/menu-dark.png">Dunkles Design</a>

[Handbuch (vereinfachtes Chinesisch)](docs/guide.md) · [Kompatibilität und Diagnose (vereinfachtes Chinesisch)](docs/guide.md#兼容性与诊断) · [Lizenzhinweise zu Drittanbietern](THIRD-PARTY.txt)

[Mitwirken](CONTRIBUTING.md) · [Verhaltenskodex](CODE_OF_CONDUCT.md) · [Sicherheitsprobleme melden](SECURITY.md)

Nenne bei einer Fehlermeldung die Versionen von Luma und Windows, wie du das Menü öffnest und mit welchen Schritten sich der Fehler reproduzieren lässt. Bei Darstellungsproblemen helfen auch die Bildschirm-Skalierung und die aktivierten visuellen Effekte. Prüfe Screenshots und Diagnoseprotokolle vor dem Teilen auf persönliche Daten.

## Star history

[![Luma Star History](https://api.star-history.com/svg?repos=ZeroByteReaper/Luma&type=Date)](https://www.star-history.com/#ZeroByteReaper/Luma&Date)

## Lizenz

Luma steht unter der [GNU Affero General Public License, ausschließlich Version 3](LICENSE) (`AGPL-3.0-only`).
