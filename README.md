<div align="center">

<img src="assets/logo.svg" alt="Bento Logo" width="104" />

# Bento

**NSH 桌面工具家族的共享原生 UI 组件库、图标库与桌面壳基础设施**

基于 **Rust + [NSH](https://github.com/longbridge/nsh) `0.10.0`** 构建，纯原生渲染，无 JavaScript 运行时开销。

<p>
  <a href="https://github.com/Summe-rsnow/Bento/tags"><img src="https://img.shields.io/github/v/tag/Summe-rsnow/Bento?style=flat-square&label=Tag&color=10b981" alt="Latest Tag" /></a>
  <img src="https://img.shields.io/badge/Rust-2024-orange?style=flat-square&logo=rust" alt="Rust 2024" />
  <img src="https://img.shields.io/badge/NSH-0.10.0-6366f1?style=flat-square" alt="NSH 0.10.0" />
  <img src="https://img.shields.io/badge/Platform-Windows%20%7C%20Android-0ea5e9?style=flat-square" alt="Platform Windows | Android" />
  <a href="LICENSE"><img src="https://img.shields.io/badge/License-Apache--2.0-146c2e?style=flat-square" alt="License Apache-2.0" /></a>
</p>

</div>

---

## 🍱 家族工具集

> 家族工具清单统一在此维护，版本徽章自动同步自 GitHub Releases / Tags。

| 工具 | 平台 | Release / Tag | 仓库 | 定位 |
|---|---|---|---|---|
| **Bento** | 桌面 & Android | [![Tag](https://img.shields.io/github/v/tag/Summe-rsnow/Bento?style=flat-square&label=&color=10b981)](https://github.com/Summe-rsnow/Bento/tags) | [Summe-rsnow/Bento](https://github.com/Summe-rsnow/Bento) | 共享原生 UI 组件库、统一 24×24 图标库与桌面/移动端壳基础设施 |
| **Mochi** | 桌面 & Android | [![Tag](https://img.shields.io/github/v/tag/Summe-rsnow/Mochi?style=flat-square&label=&color=10b981)](https://github.com/Summe-rsnow/Mochi/tags) | [Summe-rsnow/Mochi](https://github.com/Summe-rsnow/Mochi) | 共享漫画与小说阅读领域引擎（分页、繁简转换、图片 LRU 与沉浸阅读器 UI） |
| **Wonton** | Windows | [![Release](https://img.shields.io/github/v/release/Summe-rsnow/Wonton?style=flat-square&label=&color=1a73e8)](https://github.com/Summe-rsnow/Wonton/releases) | [Summe-rsnow/Wonton](https://github.com/Summe-rsnow/Wonton) | Antigravity 进程级独立代理与多账号额度管理工具 |
| **Sundae** | Windows | [![Release](https://img.shields.io/github/v/release/Summe-rsnow/Sundae?style=flat-square&label=&color=f43f5e)](https://github.com/Summe-rsnow/Sundae/releases) | [Summe-rsnow/Sundae](https://github.com/Summe-rsnow/Sundae) | Windows Scoop 轻快原生桌面软件包管理器 |
| **Ramen** | Windows | [![Release](https://img.shields.io/github/v/release/Summe-rsnow/Ramen?style=flat-square&label=&color=f97316)](https://github.com/Summe-rsnow/Ramen/releases) | [Summe-rsnow/Ramen](https://github.com/Summe-rsnow/Ramen) | Windows 毫秒级 NTFS 全盘文件极速搜索工具 |
| **Mango** | 桌面 & Android | [![Release](https://img.shields.io/github/v/release/Summe-rsnow/Mango?style=flat-square&label=&color=10b981)](https://github.com/Summe-rsnow/Mango/releases) | [Summe-rsnow/Mango](https://github.com/Summe-rsnow/Mango) | 轻量高性能原生本地漫画与小说阅读器 |
| **Matcha** | 桌面 & Android | [![Release](https://img.shields.io/github/v/release/Summe-rsnow/Matcha?style=flat-square&label=&color=10b981)](https://github.com/Summe-rsnow/Matcha/releases) | [Summe-rsnow/Matcha](https://github.com/Summe-rsnow/Matcha) | 轻量纯净原生在线漫画与轻小说阅读器 |
| **Baozi** | Windows | [![Release](https://img.shields.io/github/v/release/Summe-rsnow/Baozi?style=flat-square&label=&color=10b981)](https://github.com/Summe-rsnow/Baozi/releases) | [Summe-rsnow/Baozi](https://github.com/Summe-rsnow/Baozi) | 轻量原生 Steam 加速、脚本注入、账号切换与自动挂卡工具 |

---

## ✨ 核心模块

| 模块 | 职责 |
|---|---|
| `ui` | 100% 语义化 `theme()` 组件层（按钮、表单、滑块、导航/移动端底栏、菜单、气泡、弹窗、底部动作表、进度条、骨架屏、异步四态壳、设置行 `setting_row`、`section_title_with_icon`、`close_behavior_selector`/`radio_group`、`accent_color_picker` 与焦点环），零硬编码色值 |
| `ui::icons` | `build.rs` 自动扫描 `assets/icons/*.svg` 的统一 24×24 矢量图标库（支持 `by_name` / `svg_icon_by_name` 按名消费）、`brand_mark_svg` 与 `CachedTrayIcon` |
| `shell` | 隐藏标题栏窗口壳、移动端平台检测（`is_mobile_platform`）、Edge-to-Edge 移动端壳原语（`mobile_top_bar`、`mobile_top_bar_with_below`、`mobile_touch_icon`、`floating_dock`、`floating_dock_item`、`mobile_aware_notice_overlay`）、窗口尺寸/位置记忆、浅/深/跟随系统主题切换、静默启动、托盘、关闭策略与 NSH `0.10.0` 原生文件操作（`open_path` / `reveal_path` / `pick_save_path` / `move_to_trash`） |
| `responsive` | 跨平台安全区域、响应式网格与密度原语（`SafeInsets`、`effective_safe_insets`、`ViewportClass`、`LayoutMetrics`、`CardGridSpec`、`CardSize`、`page_scroll_body`、`page_scroll_body_adaptive`、`bottom_scroll_clearance`、`bottom_scroll_clearance_or`、`page_horizontal_padding`，均已重导出至 `bento::shell::*`） |
| `theme_accent` | 动态主题色派生引擎（`accent = "system"` Android 13+ Material You 动态取色与桌面实时跟随 + 6 套预设 + 自定义 `#RRGGBB`），配合 `bind_accent_theme` 与全局字号缩放 `apply_font_scale`（`setFontScale`）生成明暗语义 Token |
| `notifications` | 跨平台系统通知与静默限流进度通知、应用角标封装 |
| `system_status` | 跨平台本地时间（`HH:MM`）与电池电量/充电状态读取（Windows / macOS / Linux / Android） |
| `i18n` | 资源化 `assets/locales/*.json` 简体中文 / English 实时双语切换与可复用 `LocaleCatalog` 加载器 |
| `autostart` | 跨平台开机自启（Windows 注册表 / macOS LaunchAgents / Linux XDG），默认支持 `--silent` 静默驻留托盘 |
| `hotkey` | 全局快捷键校验、异步注册/防竞态绑定与主窗口显隐切换 |
| `drag_list` | 垂直卡片列表拖拽排序控制器与动画插值（自动遵循 `reduce_motion`） |
| `updater` | `AppMeta`、GitHub Releases SemVer 更新检测（`run_update_check` / `trigger_update_check`，强制 HTTPS 链接）与共用「关于与更新」弹窗 |
| `format` | 字节体积、千分位计数、Windows `FILETIME` 本地时间格式化与跨平台安全文件名清洗（`sanitize_filename_segment`） |
| `testing` | 轻量内存存储后端 `MemoryStorage`（`StorageBackend`），供单元测试与 `nsh_testing::Headless` 复用 |
| `settings_store` | 统一跨应用配置存储（`AppSettingsStore` / `AppSettingsData`）：持久化主题模式、动态强调色、字号缩放、语言、关闭行为、动效偏好与快捷键 |
| `keymap` | 桌面快捷键注册表、侧键导航（`bind_aux_navigation`）与可视化按键录制/解绑（`shortcut_recorder_button` / `keymap_settings_card`），自动屏蔽保留键并解决冲突 |
| `motion` | Motion 2.1 物理弹簧预设（`press_spring` / `selection_spring` / `sheet_spring` / `drag_release_spring_with_velocity`）、3 态 `MotionPreference`、全局触感开关（`haptics_enabled` / `trigger_haptic`）与毛玻璃 `effective_glass` 回退 |
| `theme.json` | 家族共用浅色 / 深色语义色 Token（`DEFAULT_THEME_JSON`） |

---

## 🚀 使用与开发

在下游应用的 `Cargo.toml` 中按 [Git Tag](https://github.com/Summe-rsnow/Bento/tags) 引入：

```toml
[dependencies]
bento = { git = "https://github.com/Summe-rsnow/Bento.git", tag = "v2.1.4" }

# 离线应用（如 Mango）可关闭 `updater` 以裁剪 `ureq` + `rustls`：
# bento = { git = "https://github.com/Summe-rsnow/Bento.git", tag = "v2.1.4", default-features = false, features = ["desktop", "mobile", "keymap", "tray", "autostart"] }
```

下游工程可直接复用 `Summe-rsnow/Bento/.github/workflows/reusable-{ci,release-windows,release-android}.yml@v2.1.4` 标准化 CI 与 Windows / Android 单架构发版流水线。

下游应用在 `src/ui/icons.rs` 中一行 `pub use bento::ui::icons::*;` 即可复用全部通用图标，仅需托管自身的 `assets/logo-mark.svg` 与 `assets/tray-icon.png`。

```bash
cargo test
```

### 📱 移动端 / 双端 Shell 与自适应容器原语

双端应用（`Matcha`、`Mango`）可直接从 `bento::shell::*` 与 `bento::ui::*` 复用自适应原语：

- `mobile_top_bar` / `mobile_top_bar_with_below`：Edge-to-Edge 顶部栏，自动避让状态栏 / 刘海安全区及横向挖孔边距，左侧容器内置溢出保护。
- `mobile_touch_icon`：紧凑圆形触摸图标按钮（支持静态或响应式 `accessibility_label`、旋转 busy 态、`is_reduced_motion()`、`focus_visible` 与弹簧按压过渡）。
- `floating_dock` / `floating_dock_item` / `DockScrollTracker`：底部悬浮胶囊导航栏（共享弹簧选中胶囊、防抖滚动隐显、触觉反馈与圆角/手势条避让）。
- `bottom_sheet` / `adaptive_popover_or_sheet` / `action_sheet`：基于原生 `nsh_base::sheet()` 的底部抽屉（连续遮罩插值、惯性拖拽关闭与 Android 13+ 预测性返回）。
- `sliding_tab_strip` / `horizontal_fading_scroll`：共享弹簧滑块标签栏与 `fadingEdgeLength` 渐隐横向滚动容器。
- `CardGridSpec` / `CardSize` / `page_scroll_body`：自适应多列网格（手机/平板自动扩列）与贴边滚动壳（内边距置入 `scroll()` 内）。
- `mobile_aware_notice_overlay`：移动端自动抬升至悬浮底栏之上的全局通知浮层（`z_index(60)` + `PointerEvents::BoxNone`）。
- `bottom_scroll_clearance` / `bottom_scroll_clearance_or` / `page_horizontal_padding`：页面底部滚动避让与横向安全内边距。

---

## 📄 开源协议

[Apache License 2.0](LICENSE)
