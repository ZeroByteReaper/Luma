<p align="center">
  <img src="docs/images/luma.png" width="74" height="74" alt="">
</p>

<h1 align="center">Luma</h1>

<p align="center">
  <strong>在 Windows 11 上，用回能自由排列磁贴的开始菜单。</strong><br>
  输入拼音找应用，把常用工具排在顺手的位置。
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
  <strong>简体中文</strong> ·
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
    <img src="docs/images/menu-light.gif" width="860" alt="Luma 菜单从开始按钮沿曲线展开，光晕随鼠标移动，随后菜单收回按钮处。">
  </picture>
</p>

<p align="center">
  <a href="#快速开始">快速开始</a> ·
  <a href="#功能演示">功能演示</a> ·
  <a href="#常见问题">常见问题</a> ·
  <a href="#从源码构建">从源码构建</a> ·
  <a href="docs/guide.md">使用手册</a>
</p>

## 快速开始

**[下载 Luma.exe · Windows 11 x64](https://github.com/ZeroByteReaper/Luma/releases/download/v0.16.1/Luma.exe)**

双击下载的 `Luma.exe` 即可运行。图标已内置，无需安装或下载其他文件。也可以[从源码构建](#从源码构建)。

Luma 支持上方列出的 10 种语言，默认选择「跟随系统」。若 Windows 显示语言不在其中，界面使用英语。点击引导页顶部的地球图标即可切换，选择立即生效并单独保存，无需更改启动设置。预览模式下不会保存。

第一次打开时，在「启动设置」里选一种唤起方式，点击「开始使用」。建议先保留系统菜单，试试输入 `jsq` 再按 <kbd>Enter</kbd> 打开计算器。

| 启动设置 | 如何打开或收起 Luma | 点击任务栏开始按钮 |
| --- | --- | --- |
| 保留 Windows 开始菜单（全新安装默认） | <kbd>Ctrl</kbd> + <kbd>Win</kbd> | 打开系统菜单 |
| 替换原生开始菜单 | <kbd>Win</kbd> 或 <kbd>Ctrl</kbd> + <kbd>Esc</kbd> | 打开或收起 Luma |

**选择替换后，单按 <kbd>Win</kbd> 即可。** 此时 <kbd>Ctrl</kbd> + <kbd>Win</kbd> 不再唤起 Luma。要切换语言或改回系统菜单，点右上角的齿轮，进入「语言、启动设置与使用指南」修改。选择「退出 Luma」也会立即恢复系统入口。

## 为什么用 Luma

- **记得位置，就点磁贴。** 把终端和编辑器放在一起，把时钟设为宽磁贴，给下一款常用工具留个空位。下次打开，磁贴还在原来的位置。
- **记得名字，就直接打字。** `计算器`、`jisuanqi`、`jsq` 和 `calc` 都能找到计算器。刚装的软件会出现在「最近添加」，也可以点「A–Z」跳到对应字母。
- **用一个搜索框找应用和文件。** 回车打开选中的应用，按 <kbd>Ctrl</kbd> + <kbd>Enter</kbd> 把文件名交给 [Arke](https://github.com/Koimsurai/Arke)。Luma 无需单独建立文件索引。
- **菜单从开始按钮展开。** 收起菜单时，「神灯动画」会让菜单沿曲线回到当前屏幕的开始按钮。可以在「视觉效果」里单独关闭。Windows 关闭动画时会自动跳过。
- **收起后自动释放绘图资源。** 界面用 Rust、Direct2D 和 DirectWrite 绘制，无需 WebView2。液态玻璃、贴近光晕和弹性拖拽可以单独关闭。
- **常用入口就在底栏。** 一键打开桌面、下载、文档和图片。电源菜单提供锁定、休眠、关机和重启。

## 功能演示

<table>
  <tr>
    <td width="50%" valign="top">
      <img src="docs/images/search.gif" width="100%" alt="输入 jsq 找到计算器，再输入报告.pdf 并用 Ctrl + Enter 搜索文件"><br>
      <strong>拼音搜索与文件搜索</strong><br>
      输入首字母就能筛选应用。想找文件时，点「Arke 搜文件」即可在 Arke 中查看结果。
    </td>
    <td width="50%" valign="top">
      <img src="docs/images/tiles.gif" width="100%" alt="拖动文件资源管理器磁贴时，旁边的设置磁贴滑到空位"><br>
      <strong>磁贴跟着手势让位</strong><br>
      从左侧把应用拖进分组，右键选择小、中、宽、大四种尺寸。松手保存，按 Esc 取消。
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <img src="docs/images/glass.gif" width="100%" alt="依次调节透明度和模糊度，玻璃后的山景随之变化"><br>
      <strong>调出适合桌面的玻璃效果</strong><br>
      用两条滑轨分别控制背景透明度和模糊度。菜单跟随 Windows 的深浅色主题。
    </td>
    <td width="50%" valign="top">
      <img src="docs/images/keys.gif" width="100%" alt="保留系统菜单时按 Ctrl 加 Win，替换后单按 Win"><br>
      <strong>选择你习惯的快捷键</strong><br>
      先用 Ctrl + Win 试用，再决定是否接管开始按钮。开机自启动可以单独设置。
    </td>
  </tr>
  <tr>
    <td width="50%" valign="middle">
      <img src="docs/images/genie.gif" width="100%" alt="Luma 从任务栏的开始按钮展开，关闭时沿曲线收回原处">
    </td>
    <td width="50%" valign="middle">
      <strong>神灯动画</strong><br>
      无论开始按钮靠左还是居中，菜单都会从按钮所在的位置展开。打开应用或收起菜单时，菜单会沿曲线回到按钮处。拖动滑条可在 0.5× 到 2.0× 之间调速，预览会立即按新速度重播。默认速度为 0.6×。<br><br>
      <strong>预览与调速</strong> · 认识 Luma → 神灯动画<br>
      <strong>开关</strong> · 齿轮 → 视觉效果 → 神灯动画
    </td>
  </tr>
</table>

以上动图来自 Luma 的引导演示。从齿轮菜单进入「语言、启动设置与使用指南 → 认识 Luma」可以随时重看。

### 用 Arke 搜索文件

1. 安装 [Arke 文件管理器](https://github.com/Koimsurai/Arke)，进入「设置 → 搜索」。以下选项名称以 Arke 0.15.1 为准。
2. 开启「搜索整台电脑」，在「要搜索的驱动器」中选中至少一个本地固定磁盘。
3. 在 Luma 输入文件名或关键词，例如 `报告.pdf`，按 <kbd>Ctrl</kbd> + <kbd>Enter</kbd>。

只有主动提交文件搜索时，Luma 才通过 [Arke 的命令行接口](https://github.com/Koimsurai/Arke/blob/v0.15.1/docs/integration.md) 传递关键词。文件索引和结果由 Arke 管理。没有安装 Arke 也能正常搜索应用。

## 常见问题

<details>
<summary><strong>选错语言，看不懂菜单了怎么办？</strong></summary>

在 Luma 所在文件夹打开 PowerShell，运行 `.\Luma.exe --guide`。点击引导页左上方 Luma 旁边的地球图标，直接选择「简体中文」。列表第一项可以恢复「跟随系统」。

应用名称由 Windows 提供。切换语言会更新默认磁贴分组的标题，保留你自己起的名字。

<img src="docs/images/language-menu.png" width="720" alt="引导页顶部的地球图标展开了语言列表，第一项是跟随系统">

</details>

<details>
<summary><strong>怎样检查 Luma 更新或关闭提醒？</strong></summary>

点击右上角齿轮，在菜单底部的版本号旁手动检查更新。齿轮上的红点表示有新的正式版。查看更新日志后，可以选择 24 小时后再提醒，也可以跳过这次更新，等下一版发布后再收到提醒。手动检查仍可找到跳过的版本。

自动检查默认开启。Luma 启动 30 秒后会在后台检查 [GitHub Releases](https://github.com/ZeroByteReaper/Luma/releases)，之后每 24 小时检查一次。后台检查失败时不会弹窗。要关闭自动检查，在引导页的「启动设置」里关闭对应开关，点击「开始使用」保存。

只有点击发布页按钮才会打开 GitHub，Luma 不会自动下载或安装。检查时不发送本地文件、应用列表或搜索内容。预览和诊断模式不连接 GitHub，更新状态缓存在 `updates-v1.json`。

</details>

<details>
<summary><strong>怎样恢复原生开始菜单，或退出 Luma？</strong></summary>

在「语言、启动设置与使用指南」中选择「保留 Windows 开始菜单」，点击「开始使用」。如果希望下次登录也不运行 Luma，先关闭「开机自启动」并保存，再从齿轮菜单选择「退出 Luma」。

如果快捷键没有响应，可以重新运行 `Luma.exe` 打开菜单，或在程序目录执行 `.\Luma.exe --quit`。

</details>

<details>
<summary><strong>为什么刚装的应用还没出现？</strong></summary>

Luma 会监听开始菜单快捷方式和 Windows 应用包变化。等 Windows 完成登记后，列表会自动更新。也可以在齿轮菜单里选择「刷新应用列表」。没有注册开始菜单入口的便携程序可能不会出现。

</details>

<details>
<summary><strong>为什么没有「Arke 搜文件」按钮？</strong></summary>

确认 Arke 已开启整机搜索并选过磁盘，然后清空 Luma 的搜索框，重新输入关键词。Luma 会检查 Arke 的安装记录和默认目录，放在自定义目录的便携版可能无法识别。

</details>

<details>
<summary><strong>收起菜单后，为什么任务管理器里还有 Luma？</strong></summary>

Luma 在后台等待快捷键，保留应用索引和原始图标。连续收起 3 秒后释放大位图，15 秒后再释放文字排版缓存和玻璃图层。短时间内重新打开可以复用已有资源。

</details>

<details>
<summary><strong>布局和设置保存在哪里？</strong></summary>

在资源管理器地址栏输入 `%LOCALAPPDATA%\LumaStart`。备份磁贴布局时复制 `layout-v2.json`。界面语言、外观、唤起方式和最近添加记录也分别保存在这个目录。开机自启动由当前用户的 Windows 启动项管理。

</details>

## 从源码构建

在 Windows 11 x64 上安装 Rust stable（MSVC）和 Visual Studio C++ Build Tools（含 Windows SDK），在项目根目录运行以下 PowerShell 命令。

```powershell
cargo test --release --locked
cargo build --release --locked
.\target\release\Luma.exe --guide
```

## 文档与反馈

<a href="docs/images/menu-light.png">浅色界面</a> · <a href="docs/images/menu-dark.png">深色界面</a>

[使用手册](docs/guide.md) · [兼容性与诊断](docs/guide.md#兼容性与诊断) · [第三方许可声明](THIRD-PARTY.txt)

[贡献指南](CONTRIBUTING.md) · [社区行为准则](CODE_OF_CONDUCT.md) · [安全报告](SECURITY.md)

反馈问题时，请附上 Luma 版本、Windows 版本、唤起方式和复现步骤。显示异常时，请一并说明屏幕缩放比例和已开启的视觉效果。分享截图或诊断日志前，请检查其中的个人信息。

## Star history

[![Luma Star History](https://api.star-history.com/svg?repos=ZeroByteReaper/Luma&type=Date)](https://www.star-history.com/#ZeroByteReaper/Luma&Date)

## 许可证

Luma 采用 [GNU Affero 通用公共许可证第 3 版](LICENSE)（`AGPL-3.0-only`）。
