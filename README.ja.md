<p align="center">
  <img src="docs/images/luma.png" width="74" height="74" alt="">
</p>

<h1 align="center">Luma</h1>

<p align="center">
  <strong>タイルを自由に並べられるスタートメニューを、Windows 11 でも。</strong><br>
  アプリをピンインで検索し、よく使うツールを手の届く場所に。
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
  <strong>日本語</strong> ·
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
    <img src="docs/images/menu-light.gif" width="860" alt="スタートボタンから Luma のメニューが広がり、ポインターに沿って淡い光が移動した後、メニューがボタンに戻ります。">
  </picture>
</p>

<p align="center">
  <a href="#はじめに">はじめに</a> ·
  <a href="#機能デモ">機能デモ</a> ·
  <a href="#よくある質問">よくある質問</a> ·
  <a href="#ソースからビルド">ソースからビルド</a> ·
  <a href="docs/guide.md">ユーザーガイド（中国語簡体字）</a>
</p>

## はじめに

**[Luma.exe をダウンロード · Windows 11 x64](https://github.com/ZeroByteReaper/Luma/releases/download/v0.16.1/Luma.exe)**

ダウンロードした `Luma.exe` をダブルクリックすると Luma が起動します。アイコンは実行ファイルに組み込まれています。インストールや追加ファイルは不要です。[ソースからビルド](#ソースからビルド)することもできます。

Luma は上記の 10 言語に対応しています。既定の「システム言語に合わせる」では Windows の表示言語を使用し、未対応の場合は英語で表示します。ガイド上部の地球アイコンで変更すると、すぐに反映され、起動設定とは別に保存されます。プレビュー時は保存されません。

初回起動時に「起動設定」でメニューの呼び出し方を選び、「始める」をクリックします。まずは Windows のスタートメニューを残したまま、アプリ名を入力して <kbd>Enter</kbd> を押してみてください。

| 起動設定 | Luma を開く・閉じる | タスクバーのスタートボタンをクリックしたとき |
| --- | --- | --- |
| Windows のスタートを維持（新規インストール時の既定値） | <kbd>Ctrl</kbd> + <kbd>Win</kbd> | Windows のメニューを開く |
| スタートメニューを置き換える | <kbd>Win</kbd> または <kbd>Ctrl</kbd> + <kbd>Esc</kbd> | Luma を開く・閉じる |

**置き換えた後は <kbd>Win</kbd> だけで開けます。** このモードでは <kbd>Ctrl</kbd> + <kbd>Win</kbd> で Luma は開きません。表示言語や起動方法を変えるには、右上の歯車から「言語・起動設定・使い方」を開いて設定を変更します。「Luma を終了」で終了した場合も、すぐに Windows のスタートメニューに戻ります。

## Luma の特長

- **位置を覚えていれば、タイルをクリック。** ターミナルとエディターを隣に置き、時計を横長にして、次に追加するツールのために 1 マス空けておけます。次に開いても配置はそのままです。
- **名前を覚えていれば、そのまま入力。** `電卓` や `calc` と入力すると電卓が見つかります。インストールしたばかりのアプリは「最近追加したアプリ」に表示されます。「A–Z」から頭文字を選んで一覧を移動することもできます。
- **アプリもファイルも同じ検索欄から。** <kbd>Enter</kbd> で選択中のアプリを開き、<kbd>Ctrl</kbd> + <kbd>Enter</kbd> でファイル名を [Arke](https://github.com/Koimsurai/Arke) に渡します。Luma が独自にファイルのインデックスを作る必要はありません。
- **メニューは現在の画面のスタートボタンから広がり、閉じると同じ場所に戻ります。** 「視覚効果」で「ジニーアニメーション」を個別にオフにできます。Windows でアニメーションが無効な場合は自動的に省略されます。
- **メニューを閉じると描画リソースを自動解放。** Rust、Direct2D、DirectWrite で描画するため、WebView2 は不要です。ガラス効果、ポインターに反応する光、ドラッグ時のタイルの移動は個別に無効にできます。
- **よく使う操作は下部のバーに。** デスクトップ、ダウンロード、ドキュメント、ピクチャをワンクリックで開けます。電源メニューからはロック、休止状態、シャットダウン、再起動を選べます。

## 機能デモ

<table>
  <tr>
    <td width="50%" valign="top">
      <img src="docs/images/search.gif" width="100%" alt="jsq と入力して電卓を見つけた後、报告.pdf と入力して Ctrl + Enter でファイルを検索"><br>
      <strong>ピンイン検索とファイル検索</strong><br>
      ピンインの頭文字でアプリを絞り込めます。ファイルを探すときは「Arke でファイル検索」をクリックすると Arke で結果が開きます。
    </td>
    <td width="50%" valign="top">
      <img src="docs/images/tiles.gif" width="100%" alt="エクスプローラーのタイルをドラッグすると、隣の設定タイルが空いた場所に移動"><br>
      <strong>ドラッグすると周りのタイルが移動</strong><br>
      左の一覧からアプリをグループにドラッグ。右クリックで小、中、横長、大の 4 サイズを選べます。マウスを離すと配置が保存され、Esc でキャンセルできます。
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <img src="docs/images/glass.gif" width="100%" alt="透明度とぼかしを順に調整すると、ガラス越しに見える山の風景が変化"><br>
      <strong>デスクトップに合わせてガラス効果を調整</strong><br>
      2 本のスライダーで背景の透明度とぼかしを別々に調整できます。ライトとダークの切り替えは Windows のテーマに連動します。
    </td>
    <td width="50%" valign="top">
      <img src="docs/images/keys.gif" width="100%" alt="Windows のメニューを残す場合は Ctrl と Win、置き換えた後は Win のみを押す"><br>
      <strong>使い慣れたキーで呼び出す</strong><br>
      Ctrl + Win で試してから、スタートボタンで Luma を開くかどうかを決められます。サインイン時の自動起動は別に設定できます。
    </td>
  </tr>
  <tr>
    <td width="50%" valign="middle">
      <img src="docs/images/genie.gif" width="100%" alt="Luma がスタートボタンから広がり、閉じるときに弧を描いて元の位置に戻る様子">
    </td>
    <td width="50%" valign="middle">
      <strong>ジニーアニメーション</strong><br>
      スタートボタンが左寄せでも中央揃えでも、その位置からメニューが広がります。アプリを起動するかメニューを閉じると、弧を描いてボタンに戻ります。スライダーで 0.5 倍から 2.0 倍まで速度を変えて、すぐにプレビューできます。初期設定は 0.6 倍です。<br><br>
      <strong>プレビューと速度調整</strong> · Luma の紹介 → ジニーアニメーション<br>
      <strong>オン／オフ</strong> · 歯車 → 視覚効果 → ジニーアニメーション
    </td>
  </tr>
</table>

これらのアニメーションは Luma の初回ガイドで使われているものです。歯車メニューの「言語・起動設定・使い方 → Luma の紹介」からいつでも見直せます。

### Arke でファイルを検索する

1. [ファイルマネージャー Arke](https://github.com/Koimsurai/Arke) をインストールし、「設定 → 検索」を開きます。以下の項目名は Arke 0.15.1 の中国語（簡体字）版に基づいています。
2. 「搜索整台电脑」で PC 全体の検索を有効にし、「要搜索的驱动器」でローカルの固定ドライブを 1 台以上選択します。
3. Luma に `报告.pdf` などのファイル名やキーワードを入力し、<kbd>Ctrl</kbd> + <kbd>Enter</kbd> を押します。

Luma が [Arke のコマンドラインインターフェイス](https://github.com/Koimsurai/Arke/blob/v0.15.1/docs/integration.md) にキーワードを渡すのは、ユーザーがファイル検索を実行したときだけです。インデックスと検索結果は Arke が管理します。Arke をインストールしていなくてもアプリは検索できます。

## よくある質問

<details>
<summary><strong>メニューが読めない言語になったときは？</strong></summary>

Luma のフォルダーで PowerShell を開き、`.\Luma.exe --guide` を実行します。ガイド左上の Luma の横にある地球アイコンをクリックし、「日本語」を選びます。一覧の先頭を選ぶと「システム言語に合わせる」に戻ります。

アプリ名は Windows の表示に従います。既定のタイルグループ名は言語に合わせて変わりますが、自分で付けた名前はそのままです。

<img src="docs/images/language-menu.png" width="720" alt="ガイド上部の言語一覧。先頭の項目でシステム言語に戻せます。">

</details>

<details>
<summary><strong>Luma の更新を確認したり、自動チェックをオフにしたりするには？</strong></summary>

歯車メニューの下部にあるバージョン番号の横から手動で確認できます。歯車の赤い点は新しい正式版のお知らせです。変更内容を確認し、24 時間後に再通知するか、次のバージョンが出るまで今回の更新をスキップできます。スキップした版も手動で確認できます。

自動チェックは既定でオンです。Luma の起動から 30 秒後、その後は 24 時間ごとにバックグラウンドで [GitHub Releases](https://github.com/ZeroByteReaper/Luma/releases) を確認します。自動チェックに失敗しても通知は表示されません。無効にするにはガイドの「起動設定」で自動チェックをオフにし、「始める」をクリックして保存します。

GitHub のリリースページはボタンを押したときだけ開きます。自動ダウンロードや自動インストールは行いません。確認時にローカルファイル、アプリ一覧、検索内容を送信することはありません。プレビュー・診断モードでは GitHub に接続しません。更新状況は `updates-v1.json` に保存されます。

</details>

<details>
<summary><strong>Windows のスタートメニューに戻すには？ Luma を終了するには？</strong></summary>

「言語・起動設定・使い方」で「Windows のスタートを維持」を選び、「始める」をクリックします。次回のサインイン時にも Luma を起動したくない場合は、「Windows と同時に起動」をオフにして保存してから、歯車メニューで「Luma を終了」を選びます。

ショートカットキーが反応しないときは、`Luma.exe` をもう一度実行してメニューを開くか、プログラムのフォルダーで `.\Luma.exe --quit` を実行して終了できます。

</details>

<details>
<summary><strong>インストールしたばかりのアプリが見つからないのはなぜですか？</strong></summary>

Luma はスタートメニューのショートカットと Windows アプリパッケージの変更を監視しています。Windows での登録が完了すると一覧が自動更新されます。歯車メニューの「アプリ一覧を更新」で手動更新もできます。スタートメニューに登録されていないポータブルアプリは表示されないことがあります。

</details>

<details>
<summary><strong>「Arke でファイル検索」ボタンが表示されません。</strong></summary>

Arke で PC 全体の検索が有効になっており、検索対象のドライブが選択されていることを確認します。その後、Luma の検索欄を空にしてキーワードを入力し直してください。Luma は Arke のインストール情報と既定のフォルダーを調べるため、別のフォルダーに置いたポータブル版を検出できない場合があります。

</details>

<details>
<summary><strong>メニューを閉じてもタスクマネージャーに Luma が残るのはなぜですか？</strong></summary>

Luma はバックグラウンドでショートカットキーの入力を待ち、アプリのインデックスと元のアイコンを保持します。メニューを閉じたまま 3 秒経つと大きなビットマップを、15 秒経つとテキストレイアウトのキャッシュとガラス効果のレイヤーを解放します。すぐに開き直した場合は既存のリソースを再利用できます。

</details>

<details>
<summary><strong>タイルの配置や設定はどこに保存されますか？</strong></summary>

エクスプローラーのアドレスバーに `%LOCALAPPDATA%\LumaStart` と入力します。タイルの配置をバックアップするには `layout-v2.json` をコピーしてください。表示言語、外観、呼び出し方法、最近追加したアプリの記録もそれぞれこのフォルダーに保存されます。自動起動は現在のユーザーの Windows スタートアップ項目で管理されます。

</details>

## ソースからビルド

Windows 11 x64 に Rust 安定版（MSVC）と Visual Studio C++ Build Tools（Windows SDK を含む）をインストールし、プロジェクトのルートで以下の PowerShell コマンドを実行します。

```powershell
cargo test --release --locked
cargo build --release --locked
.\target\release\Luma.exe --guide
```

## ドキュメントとフィードバック

<a href="docs/images/menu-light.png">ライトモード</a> · <a href="docs/images/menu-dark.png">ダークモード</a>

[ユーザーガイド（中国語簡体字）](docs/guide.md) · [互換性と診断](docs/guide.md#兼容性与诊断) · [サードパーティのライセンス](THIRD-PARTY.txt)

[貢献ガイド](CONTRIBUTING.md) · [行動規範](CODE_OF_CONDUCT.md) · [脆弱性の報告](SECURITY.md)

不具合を報告する際は、Luma と Windows のバージョン、メニューの呼び出し方法、再現手順を添えてください。表示の問題については、画面の拡大率と有効な視覚効果もお知らせください。スクリーンショットや診断ログを共有する前に、個人情報が含まれていないか確認してください。

## Star history

[![Luma Star History](https://api.star-history.com/svg?repos=ZeroByteReaper/Luma&type=Date)](https://www.star-history.com/#ZeroByteReaper/Luma&Date)

## ライセンス

Luma には [GNU Affero General Public License バージョン 3 のみ](LICENSE)（`AGPL-3.0-only`）が適用されます。
