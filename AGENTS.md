# Luma 仓库协作指南

本文件覆盖仓库根目录及子目录。Luma 是 Windows 11 x64 上的 Rust 原生开始菜单。先查看 `git status --short --branch` 和相关模块，保留用户尚未提交的修改。只改与当前任务有关的内容。

## 代码导航

| 入口 | 职责 |
| --- | --- |
| `main.rs`、`events.rs`、`trigger.rs` | 进程和窗口生命周期、消息分派、键鼠手势 |
| `input.rs`、`search.rs`、`arke.rs` | 输入法、应用匹配、文件查询转交 |
| `catalog.rs`、`catalog/worker.rs`、`recent.rs`、`watch.rs` | 应用和图标、最近添加、变化监听 |
| `layout.rs`、`board.rs`、`list.rs` | 磁贴位置与尺寸、拖拽、应用列表 |
| `ui.rs`、`draw.rs`、`panel.rs`、`backdrop.rs` | 命中区域、Direct2D 绘制、窗口呈现、桌面合成 |
| `guide.rs`、`guide/`、`startup.rs`、`power.rs` | 引导、启动项、系统操作 |

表内路径均相对于 `src/`。

## 保持现有行为

- 保持 Rust、Win32、Direct2D 和 DirectWrite 的原生绘制路径。避免让 WebView2、同步扫描或外部程序启动进入菜单唤起路径。
- 保留系统菜单时仅用 Ctrl + Win 唤起。接管后改用 Win、Ctrl + Esc 和开始按钮。普通 Win 组合键继续交给系统。退出后释放钩子，不持久化用户键入内容。
- 输入法组字阶段显示预编辑文字，候选框跟随搜索光标。检查从 Ctrl + K 和直接打开菜单进入搜索这两条路径。
- 应用搜索在本地完成。仅在用户点击「Arke 搜文件」或按 Ctrl + Enter 后提交非空查询，保持整机搜索和磁盘条件检查。避免建立第二份文件索引。
- 绘制优化须保留磁贴、列表、底栏和弹窗的贴近光晕。局部更新要覆盖上一帧和当前帧的影响区域。检查移出时的残影、图标边缘、玻璃关闭后的圆角和动画停止时机。
- 保留闲时分阶段回收和重新打开时的取消逻辑。测量内存时区分工作集、专用工作集和提交量。只报告实际测得的数字。
- 引导演示不能改动真实布局或系统设置。开机自启动和替换菜单由用户保存选择。测试电源菜单使用预览模式或模拟操作。

## 实施与验证

- 项目使用 Rust 2021。遵循 [CONTRIBUTING.md](CONTRIBUTING.md) 的编码约定和检查清单。在 Win32 边界明确指针有效期、资源归属和错误处理。
- 改动 Rust 后执行 `cargo fmt --all -- --check`、`cargo clippy --release --locked --all-targets -- -D warnings` 和 `cargo test --release --locked`。涉及显示时，按贡献指南补跑桌面光晕测试。写明受环境限制而没有运行的检查。
- 验证预览前先检查是否已有 Luma 实例，避免将测试操作发送到用户正在使用的实例。需要隔离时，在 `work/` 中使用专用测试副本、独立窗口类和配置目录。
- 文档变更核对相对链接、图片及多语言导航。README 的语言栏切换文档语言。仓库公开前保留 `Star history` 区块，待确认真实地址后再启用图表。
- `LICENSE` 为 GNU AGPL-3.0-only 原文。构建分发目录时包含该文件和 `THIRD-PARTY.txt`。保留第三方材料原有声明。
- 本地提交前逐项核对暂存区，排除本地工具链、构建缓存、个人数据及临时预览。将代码整理和功能变更分开，便于审查与回退。
