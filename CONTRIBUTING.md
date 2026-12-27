# 参与 Luma 开发

欢迎提交复现步骤、翻译、界面改进和代码。参与前请阅读[社区行为准则](CODE_OF_CONDUCT.md)。可能暴露用户数据或系统权限的问题，请按[安全报告指南](SECURITY.md)私下反馈。

## 准备开发环境

在 Windows 11 x64 上安装 Rust stable 和 Visual Studio C++ Build Tools（包含 Windows SDK）。使用 rustup 管理的 MSVC 工具链时，在项目根目录打开 PowerShell。

```powershell
rustup component add rustfmt clippy
cargo build --release --locked
```

构建脚本将源码根目录下的 `Luma.ico` 嵌入 `target\release\luma-start.exe`。MSVC 构建使用 Windows SDK 的 `rc.exe`，GNU 构建使用 `windres`。运行时只需 EXE。

使用自定义 `CARGO_TARGET_DIR` 时请相应调整输出路径。仓库中的 `build.cmd` 面向配置了项目专用 GNU 工具链的工作区，普通源码检出可以直接用 Cargo。

### 预览菜单

先退出已运行的 Luma。程序采用单实例模式，重复启动可能唤起原有实例。以下两条命令任选一条运行。

```powershell
.\target\release\luma-start.exe --preview
.\target\release\luma-start.exe --preview --guide
```

预览模式关闭开始手势接管和真实电源操作，引导页不会写入启动设置或语言偏好。磁贴布局和外观仍可能使用当前账户的配置。需要重置数据或验证升级时，建议使用独立的 Windows 测试账户。[使用手册](docs/guide.md)介绍了配置文件和诊断选项。

## 修改界面翻译

界面文案按功能放在 [src/i18n/](src/i18n/) 中。根据 [Language::ALL](src/i18n.rs) 的顺序填写每行译文，依次为简体中文、繁体中文、英语、日语、德语、西班牙语、巴西葡萄牙语、俄语、法语和韩语。README 顶部的语言链接顺序与代码不同。

修改后运行 `cargo test --release --locked i18n`，再从引导页顶部的地球图标切换语言，检查长文本、按钮和快捷键是否显示完整。若改动了菜单项名称，请同步对应语言的 README。

## 代码规范

- 保持 Rust 2021 风格，使用 `rustfmt.toml` 格式化。模块和函数用 `snake_case`，类型用 `UpperCamelCase`，常量用 `SCREAMING_SNAKE_CASE`。
- 把搜索、布局、快捷键状态等可独立测试的逻辑与 Win32 调用分开。修改状态转换时，补充覆盖边界条件或取消操作的测试。
- 缩小 `unsafe` 范围。在涉及指针、回调和系统资源的地方说明内存有效期、线程要求及释放责任。错误路径也要释放资源。
- 避免在窗口消息处理和输入钩子中等待磁盘扫描、子进程或网络。启动外部程序时分开传入可执行文件路径和参数。
- 交付前清除临时调试输出。若需局部豁免 Clippy 检查，说明原因并把范围限制在对应代码上。
- 依赖变化时检查 `Cargo.lock` 与 [THIRD-PARTY.txt](THIRD-PARTY.txt)。保持旧配置可读取，为新字段提供合理默认值。

## 提交前验证

```powershell
cargo fmt --all -- --check
cargo clippy --release --locked --all-targets -- -D warnings
cargo test --release --locked
cargo build --release --locked
git diff --cached --check
```

修改光晕、位图复制或窗口呈现后，在已解锁的 Windows 桌面上额外运行下面的测试。它会短暂显示一个 80 × 64 像素的窗口。

```powershell
cargo test --release --locked hover_reaches_display -- --ignored
```

按改动范围选择手动检查。提交说明中写清测试条件和未验证的部分。

| 改动范围 | 建议验证 |
| --- | --- |
| 开始手势 | 保留模式用 Ctrl + Win，替换模式用 Win、Ctrl + Esc 或点击开始按钮。检查 Win + E 等系统组合键及退出后恢复。 |
| 中文输入与搜索 | 用直接唤起和 Ctrl + K 两条路径输入拼音，检查组字、候选框位置、退格和取消。确认只有显式操作才将查询交给 Arke。 |
| 外观和拖拽 | 检查深浅色、不同缩放、全部关闭特效、列表及底栏光晕。拖拽时测试跨组移动、松手保存和 Esc 撤销。 |
| 性能 | 在同一台机器、相同布局和特效设置下记录首次打开、重复打开、移动鼠标以及收起 3 秒和 15 秒后的表现，注明内存统计口径。 |

## 提交变更

1. 用一个提交表达一项可独立审查的改动。标题简述结果，例如 `fix(input): 修正中文候选框的位置`。
2. 用 `git status --short` 和 `git diff --cached` 检查提交内容。不要提交 `work/`、`target/`、`dist/`、个人配置和未脱敏的日志或截图。
3. 说明问题、改动和验证结果。界面变化可附使用示例账户生成的截图。新增或调整功能时，同步[使用手册](docs/guide.md)和受影响的 README 译文。

## 许可

Luma 采用 [GNU AGPL 第 3 版](LICENSE)（`AGPL-3.0-only`）。提交贡献前，请确认你有权按该许可提供相应内容。引入第三方材料时，请注明来源、适用许可及需保留的声明。
