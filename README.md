<div align="center">

<img src="assets/logo.svg" alt="Bento Logo" width="112" />

# Bento

**专为 NSH 桌面工具家族打造的原生 UI 组件库、统一图标与桌面壳基础设施**

为 **Wonton**、**Sundae**、**Ramen**、**Mango**、**Baozi** 等原生桌面工具提供 100% 语义化的主题组件层、统一 24×24 矢量图标库、隐藏标题栏与系统托盘桌面壳、窗口尺寸与位置记忆、全局快捷键控制器、格式化工具、合成器驱动的拖拽排序控制器以及 GitHub Releases 更新检测能力。  
基于 **Rust + [NSH](https://github.com/longbridge/nsh) `0.8.0`** 构建，纯原生渲染，无 JavaScript 运行时开销。

<p>
  <a href="https://github.com/Summe-rsnow/Bento/releases"><img src="https://img.shields.io/badge/Version-v1.5.0-10b981?style=flat-square" alt="Version v1.5.0" /></a>
  <img src="https://img.shields.io/badge/Rust-2024-orange?style=flat-square&logo=rust" alt="Rust 2024" />
  <img src="https://img.shields.io/badge/Platform-Windows-0ea5e9?style=flat-square" alt="Platform Windows" />
  <img src="https://img.shields.io/badge/UI-NSH%20Native-6366f1?style=flat-square" alt="UI NSH Native" />
  <a href="LICENSE"><img src="https://img.shields.io/badge/License-Apache--2.0-146c2e?style=flat-square" alt="License Apache-2.0" /></a>
</p>

<p>
  <a href="#-家族工具集">家族工具集</a> ·
  <a href="#-核心模块">核心模块</a> ·
  <a href="#-统一图标管理">统一图标管理</a> ·
  <a href="#-快速开始">快速开始</a> ·
  <a href="#-项目结构">项目结构</a> ·
  <a href="https://github.com/Summe-rsnow/Bento">GitHub</a>
</p>

</div>

---

## 🍱 家族工具集

| 工具 | 当前版本 | 仓库地址 | 定位与职责 |
|---|---|---|---|
| **Bento** | `v1.5.0` | [Summe-rsnow/Bento](https://github.com/Summe-rsnow/Bento) | 共享原生 UI 组件库、统一 24×24 图标库与桌面壳基础设施 |
| **Wonton** | `v1.5.0` | [Summe-rsnow/Wonton](https://github.com/Summe-rsnow/Wonton) | 专为 Antigravity 打造的进程级独立代理与多账号额度管理工具 |
| **Sundae** | `v1.3.0` | [Summe-rsnow/Sundae](https://github.com/Summe-rsnow/Sundae) | 专为 Windows Scoop 打造的轻快原生桌面软件包管理器 |
| **Ramen** | `v1.3.1` | [Summe-rsnow/Ramen](https://github.com/Summe-rsnow/Ramen) | 专为 Windows 打造的极速桌面文件搜索与即时索引检索工具 |
| **Mango** | `v1.1.0` | [Summe-rsnow/Mango](https://github.com/Summe-rsnow/Mango) | 轻量高性能原生本地漫画阅读器 |
| **Baozi** | `v1.0.0` | [Summe-rsnow/Baozi](https://github.com/Summe-rsnow/Baozi) | 轻量、原生的 Steam 加速、脚本注入、账号切换与原生挂卡工具 |

---

## ✨ 核心模块

- **🧩 `ui` — 语义化原生组件层**
  - 完全基于 `nsh_base` 与 `theme()` 构建，零硬编码色值，天然适配浅色 / 深色双主题与键盘 `focus_visible` 焦点环（`focus_ring`）。
  - 覆盖按钮与工具栏操作（`button`、`action`、`action_busy`、`action_disabled`、`action_sm`、`action_with_icon`、`icon_action`、`icon_action_with_tip`、`icon_action_spinning_with_tip`、`segmented_icon`、`segmented_text_group`、`segmented_text_item`、`hint_tooltip`、`external_link`、`external_link_button`、`ButtonKind`、`IconKind`）、表单输入（`text_field`、`textarea`、`search_input`、`search_input_reactive`、`tag_input`、`checkbox`、`toggle_switch`、`radio_option`）、快捷键控件（`hotkey_badge`、`hotkey_editor`、`hotkey_editor_with_presets`、`DEFAULT_HOTKEY_PRESETS`）、导航与菜单控件（`sidebar_nav_item`、`sidebar_nav_item_reactive`、`filter_chip`、`styled_menu`、`styled_menu_item`、`styled_menu_item_checked`、`styled_menu_separator`、`styled_context_menu`、`styled_popover`）、进度条（`progress_bar`）以及表面与弹窗容器（`card`、`divider`、`toolbar_separator`、`section_header`、`empty_state`、`status_badge`、`notice_toast`、`modal_dialog`、`progress_modal_dialog`、`meta_row`、`confirm_dialog`）。
  - 内置 `ValueTone` 语义色调映射、`mono_font()` 等宽字体读取、统一圆角 `radius()` 以及 `MOTION_INSTANT_MS` / `MOTION_FAST_MS` / `MOTION_BASE_MS` / `MOTION_SLOW_MS` 动效时长常量，`hint_tooltip` 支持淡入/缩放动效并自动遵循 `reduce_motion`。

- **🎯 `ui::icons` — 统一家族 24×24 矢量图标与品牌标**
  - 集中维护 90 个统一风格的 24×24 `currentColor` 矢量图标常量与 `BENTO_BRAND_MARK` 品牌标（涵盖通用操作、导航、溢出菜单、阅读与缩放、文件与媒体类型、磁盘与筛选、快捷键、代理与网络服务、安全证书、多账号与机器人、游戏与客户端启动等场景，包含 `USERS`、`USER`、`BOT`、`KEY`、`SERVER`、`SHIELD`、`WIFI`、`GAMEPAD`、`FILE_CODE`、`PIN`、`LOG_OUT`、`CPU`、`ROTATE_CW`、`MORE_HORIZONTAL`、`FILE`、`IMAGE`、`VIDEO`、`MUSIC`、`ARCHIVE`、`CODE`、`BOOK`、`COLUMNS`、`STAR`、`ZOOM_IN`、`ZOOM_OUT`、`KEYBOARD`、`FOLDER_OPEN`、`ARROW_UP`、`ARROW_DOWN`、`HARD_DRIVE`、`POWER`、`FILTER`、`EYE` 等），并通过 `svg_icon` 动态绑定语义主题色。
  - 提供 `brand_mark_svg` 与 `bento_brand_mark`，保留应用 `assets/logo-mark.svg` 原生多色渐变而不覆盖内部色彩；同时提供 `png_data_uri` 将嵌入式 PNG 编码为系统托盘图标可用的 `ImageSrc`。

- **🪟 `shell` — 桌面壳、窗口记忆、托盘与系统集成**
  - **Window Model v2 与隐藏标题栏框架**：`desktop_window`、`desktop_window_with_options`（`DesktopWindowOptions`）、`init_desktop_window`、`init_desktop_window_with_options`、`restore_and_focus_window`、`is_window_fullscreen` / `set_window_fullscreen` / `toggle_window_fullscreen`、`bind_reopen_handler`、`set_window_progress` / `clear_window_progress`、`title_bar_shell`、`title_bar_right_with_theme`、`title_bar_brand`、`title_bar_brand_clickable` 与带未读更新圆点的 `about_icon_button`，适配 NSH 0.8.0 Window Model v2 与 `singleInstance` 唤起恢复、自动预留原生窗口按钮安全边距、支持窗口拖拽与任务栏进度并保证主题切换器始终靠右；当进程携带 `--silent` / `--minimized` / `--tray`（`is_silent_launch()`）启动时自动隐藏主窗口静默驻留托盘。
  - **内置双语国际化（`i18n`）**：提供 `BentoLocale`（`ZhCn` / `EnUs`）、`bento_locale()` 与 `set_bento_locale(...)`，让标题栏工具提示、主题切换、`开机自启` 开关与通知、关闭询问弹窗、托盘子菜单、全局快捷键编辑器以及 `about_dialog` / `about_dialog_with_tagline` 均可在中文与英文之间实时响应式切换。
  - **窗口尺寸与位置记忆及退出清理**：`remember_window_placement` / `remember_window_placement_with_key`（配合 `DEFAULT_WINDOW_PLACEMENT_KEY`、`save_window_placement`、`is_valid_window_placement`）在启动时恢复合法窗口位置与大小，使用 250ms 防抖自动持久化，并在最小化到托盘或 `on_app_quit` 退出时同步落盘；同时导出 `on_app_quit` 与同步封装 `register_quit_cleanup`，供下游应用在退出前确定性还原 Hosts、停止本地代理或关闭后台子进程。
  - **外观与关闭行为**：`theme_mode_segmented` 配合 `ThemeMode`（`from_key` / `as_key` / `apply` / `label`）实现「跟随系统 / 浅色 / 深色」三段切换；`bind_close_handler`、`close_behavior_submenu`、`confirm_close_dialog` 配合 `CloseBehavior`（`Ask` / `Tray` / `Exit`）统一处理关闭最小化到托盘或直接退出。
  - **悬浮反馈与本地打开**：`NoticeCenter`（配合 `NoticeTone`，普通提示 3 秒自动消失、错误提示 6 秒）提供不占布局空间的底部悬浮通知；`open_directory`、`open_local_file` 与 `reveal_in_file_manager` 跨平台调用系统文件管理器定位高亮文件或打开本地目录/文件（绕过 NSH `open_url` 对 Windows 盘符路径的限制）。

- **🚀 `autostart` — 跨平台开机自启管理**
  - 提供零额外依赖的 `is_autostart_enabled`、`enable_autostart`、`disable_autostart`、`set_autostart_enabled`、`AUTOSTART_SILENT_ARG`（`"--silent"`）、`has_silent_launch_arg` / `is_silent_launch` 与支持 `legacy_names` 迁移及自定义启动参数的 `AutoStartConfig`（含 `with_silent_arg` 与 `sync_if_enabled`）：Windows 直接调用 Win32 UTF-16 `advapi32` 注册表 API 读写 `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`（自动去除 `\\?\` 前缀并正确转义含空格路径与参数），macOS 写入 `~/Library/LaunchAgents/*.plist`，Linux 写入 `$XDG_CONFIG_HOME/autostart/*.desktop`。
  - 提供全局响应式控制器与统一 UI 辅助函数（`shell::init_autostart`、`shell::init_autostart_with_args`、`shell::init_autostart_for_test`、`shell::autostart_enabled`、`shell::refresh_autostart`、`shell::set_autostart_enabled`、`shell::title_bar_autostart_toggle`、`shell::autostart_tray_item`、`shell::autostart_menu_item`）；`init_autostart` 默认写入 `--silent` 并在启动时自动将已有非静默/旧命名自启项迁移为 `--silent` 规范项，下游应用可一行完成静默开机自启、标题栏开关与托盘菜单联动。

- **⌨️ `hotkey` — 全局快捷键绑定与窗口呼出**
  - 提供 `HotkeyBinding`（序列化配置、语法校验 `validate()` 与平台显示文本 `display_label()`）、`HotkeyStatus`（`Disabled` / `Registering` / `Registered` / `Conflict` / `Invalid`，含 `label()` 与 `tone()`）、`bind_global_hotkey`（先校验后注册、旧热键自动注销、单调代次防止异步竞态覆盖）以及 `toggle_window_visibility`。

- **📏 `format` — 通用纯展示格式化工具**
  - 提供零重依赖的 `format_bytes`（`B`/`KB`/`MB`/`GB`/`TB`/`PB`/`EB`）、`format_count`（千分位逗号分隔）、`format_filetime_utc` 与 `format_filetime_local`（精准处理 Windows `FILETIME` 本地时区与历史夏令时转换，格式化为 `YYYY-MM-DD HH:MM`）。

- **🧲 `drag_list` — 合成器驱动的拖拽排序控制器**
  - `DragList` 负责垂直卡片列表的拖拽排序状态管理、槽位高度与间距推断、滞回阈值防抖以及 `AnimatedValue` 位移插值，自动尊重系统 `reduce_motion()` 减弱动态效果设置。

- **🔄 `updater` — 应用元信息与 GitHub 更新检测**
  - 通过 `AppMeta` 描述应用名称、版本、标语、仓库 Slug、开源协议与品牌标构造器，配合 `check_latest_release`（支持代理）完成 GitHub Releases API 拉取与 SemVer 比较，并由 `about_dialog` / `about_dialog_with_tagline` 统一呈现支持双语实时切换的「关于与检查更新」模态弹窗。

- **🎨 `theme.json`（`DEFAULT_THEME_JSON`）**
  - 家族共用的浅色 / 深色语义色 Token 配置，在基础表面、强调色与边框之外扩展了 `success`、`warning`、`info`、`sidebar`、`terminal` 与 `scrim` 语义 Token。

---

## 🎨 统一图标管理

家族应用无需各自拷贝或维护几十个通用 SVG 文件，只需在自己的 `src/ui/icons.rs` 中一行 re-export `bento::ui::icons::*`，并专心托管自身品牌标与托盘图标即可：

```rust
use std::sync::OnceLock;

pub use bento::ui::icons::*;
use nsh_core::element::ImageSrc;
use nsh_core::prelude::*;

pub const BRAND_MARK: &str = include_str!("../../assets/logo-mark.svg");
const TRAY_ICON_PNG: &[u8] = include_bytes!("../../assets/tray-icon.png");

/// 使用 Bento 辅助函数渲染保留多色渐变的完整品牌标
pub fn brand_mark(size: f32) -> impl IntoElement {
    bento::ui::icons::brand_mark_svg(BRAND_MARK, size)
}

/// 缓存编码 64×64 系统托盘图标 Data URI
pub fn tray_icon_src() -> ImageSrc {
    static DATA_URI: OnceLock<ImageSrc> = OnceLock::new();
    DATA_URI
        .get_or_init(|| bento::ui::png_data_uri(TRAY_ICON_PNG))
        .clone()
}
```

### 家族 Logo 视觉规范

所有 NSH 家族项目遵循统一的品牌图标标准（详见根目录 [`PROJECT_GUIDE.md`](file:///c:/my/AI/nsh/PROJECT_GUIDE.md)）：

- **真实立体食物主体**：Logo 必须描绘对应食物的**真实立体造型**（例如 Bento 便当盒中的米饭、梅干、玉子烧、烤三文鱼、生菜、西兰花与樱桃番茄），禁止抽象色块、星形闪光或无关装饰拼接。
- **双资产输出**：`assets/logo.svg`（`1024×1024` 深海曜石圆角方砖底座 `rx="212"`）→ 栅格化 `assets/icon.png`；`assets/logo-mark.svg`（去除底座与光晕，居中裁切 `24×24`）→ 下游应用同步输出 `64×64` `assets/tray-icon.png`。
- **造型技法**：统一采用多段立体渐变、`clip-path` 内嵌环境遮蔽与高光边缘掠光，不使用粗黑卡通描边，每次重绘均须栅格化目检 PNG 成品。

---

## 🚀 快速开始

### 在家族应用中引入 Bento

在应用的 `Cargo.toml` 中通过 Git Tag 引入稳定版本 `v1.5.0`：

```toml
[dependencies]
bento = { git = "https://github.com/Summe-rsnow/Bento.git", tag = "v1.5.0" }
```

在同级目录同步开发与联调 `Bento` 时，可通过 `[patch]` 临时指向本地工作区：

```toml
[patch."https://github.com/Summe-rsnow/Bento.git"]
bento = { path = "../Bento" }
```

### 运行测试

```bash
# 克隆仓库
git clone https://github.com/Summe-rsnow/Bento.git
cd Bento

# 运行单元测试（SemVer 更新检测、拖拽槽位计算、格式化、快捷键校验、窗口位置校验与 shell 状态键往返等）
cargo test
```

---

## 📁 项目结构

```text
Bento/
├── assets/                 # 品牌 Logo 与向量标志（logo.svg / logo-mark.svg / icon.png）
├── Cargo.toml              # Crate 元信息与依赖配置（v1.5.0，Rust 2024）
├── LICENSE                 # Apache License 2.0 开源协议
├── README.md               # 项目说明文档
├── theme.json              # 家族统一浅色 / 深色语义色 Token（DEFAULT_THEME_JSON）
└── src/
    ├── lib.rs              # 库根入口：导出子模块、AutoStartConfig、AppMeta 与 DEFAULT_THEME_JSON
    ├── autostart.rs        # 跨平台开机自启（Windows Run 注册表 / macOS LaunchAgents / Linux XDG .desktop）
    ├── drag_list.rs        # 垂直卡片列表拖拽排序控制器与槽位几何计算
    ├── format.rs           # 文件大小、千分位计数与 Windows FILETIME 格式化
    ├── hotkey.rs           # 全局快捷键校验、异步注册绑定与主窗口显隐切换
    ├── i18n.rs             # Bento 双语国际化支持（BentoLocale、bento_locale / set_bento_locale）
    ├── shell.rs            # 隐藏标题栏、静默启动、窗口位置记忆、外观切换、关闭策略、托盘子菜单、全屏辅助、NoticeCenter 与文件管理器定位
    ├── updater.rs          # AppMeta、GitHub Releases SemVer 更新检测与共用关于弹窗
    └── ui/
        ├── mod.rs          # UI 层统一导出、ValueTone、focus_ring、mono_font 与动效常量
        ├── button.rs       # 按钮、图标按钮、分段文本/图标控件、提示气泡与外链
        ├── hotkey.rs       # 全局快捷键徽标（hotkey_badge）与设置编辑器（hotkey_editor）
        ├── icons.rs        # 统一家族 24×24 描边图标库、brand_mark_svg 与 png_data_uri
        ├── input.rs        # 文本输入框、多行文本框、搜索框、标签输入、复选框、开关与单选框
        ├── menu.rs         # 原生风格弹窗菜单、右键菜单与悬浮气泡容器
        ├── nav.rs          # 侧边栏导航项（含响应式与数量徽标）与过滤芯片
        ├── progress.rs     # 线性进度条
        └── surface.rs      # 卡片、分隔线、状态徽标、悬浮提示、模态弹窗、meta_row 与 confirm_dialog
```

---

## 🤝 参与贡献

欢迎提交 Issue 或 Pull Request 来完善 Bento！  
提交前请确保 `cargo test` 全部通过且无编译警告，新增控件遵循 `theme()` 语义色 Token 与 `focus_visible` 无障碍规范。

## 📄 开源协议

本项目基于 [Apache License 2.0](LICENSE) 开源。
