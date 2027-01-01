# Bento 2.1 Design System & Motion Specification

> Scope: Shared UI component library, semantic token layer, adaptive Desktop/Mobile shell, persistent `AppSettingsStore`, Desktop Keymap & Shortcut Recorder, Motion 2.1 physical springs, and 3-Flow Component Gallery (`Bento/`).
> Baseline: NSH `0.12.0` · Bento `v2.4.0` · Status: **NSH 0.12.0 Platform Upgrade (`v2.4.0` — Native Reduce Motion & Interrupted Motion, TitleBar Padding `#8994`, Android Cutout-in-Sheet Note `#6556`, Unchecked Desktop Shortcut & `runasoriginaluser` Installer Defaults, Surface Submodule Split)**

---

## 1. Design Principles & Platform Targets

1. **Flat Workspace, Clear Affordances**: The base window surface stays flat. Hierarchy comes from spacing, hairline borders (`1pt`), and restrained background contrast—never nested heavy borders or decorative gradients on every card.
2. **One Primary Action per Region**: Reserve solid `ButtonKind::Primary` for the single committal action of a decision zone; use `Secondary` for ordinary actions, `Ghost` for quiet inline/toolbar actions, and `Destructive` for irreversible actions.
3. **Selection ≠ Hover ≠ Focus**:
   - **Hover**: Subtle pointer-only background/foreground wash (`H`, 120ms ease-out). Never lingers on touch devices.
   - **Selected / Checked**: Persistent low-contrast tinted surface (`accent` / `accent-foreground`) + weight/indicator or sidebar accent bar.
   - **Focus Visible**: Independent `2pt` outward `ring` (`focus_ring`), never clipped by ancestors or replaced by hover tint.
4. **Target Families**:
   - **Desktop (`Windows` / `macOS` / `Linux`)**: Compact pointer controls, hidden-title-bar window shell, keyboard navigation & shortcuts, system tray integration.
   - **Mobile (`Android` / `iOS`)**: Edge-to-Edge safe areas (`effective_safe_insets`), `44pt` (`≥48dp` Android) minimum touch targets, bottom action sheets, floating capsule dock, hardware/system back handling.
5. **Token-Only Presentation**: Zero raw `rgb(0x...)` or hex literals in `Bento/src/` or `Bento/examples/`. All colors resolve through `nsh_base::theme()`, `bento::ui::color(...)`, or semantic role helpers backed by `theme.json`.

---

## 2. Geometry, Spacing, Typography & Icon Scales

### 2.1 Spacing Scale
- **Canonical steps**: `4 / 8 / 12 / 16 / 24 / 32` pt (`2pt` reserved strictly for documented optical adjustments).
- **Relationships**:
  - Compact inline / icon-to-label: `4–8pt` (`gap_1` / `gap_2`)
  - Form row / card interior: `12–16pt` (`gap_3` / `gap_4`, `p_3` / `p_4`)
  - Between groups / major sections: `16–24pt` (`gap_4` / `gap_6`)
  - Empty-state / page-band breathing room: `32pt` (`gap_8` / `p_8`)

### 2.2 Control Heights & Hit Targets
- **Desktop Tiers**:
  - **Compact (`sm`)**: `28pt` (M2 target; preserving existing `26pt` row / `30pt` toolbar slot compatibility during M3 migration so existing toolbars do not wrap)
  - **Standard (`md`)**: `34pt` (preserving existing `32pt` `action` / `34pt` `sidebar_nav_item` compatibility until M3 sweep)
  - **Emphasized (`lg`)**: `40pt`
- **Mobile Tiers**:
  - `LayoutMetrics::for_platform(true).min_touch_target = 44.0` pt (`mobile_touch_icon` `44×44pt`);
  - `action_sheet` rows, `bottom_nav_item`, `floating_dock_item`, mobile menu rows: `≥48pt` height (`62×48pt` dock items).

### 2.3 Radius & Borders
Derived from `theme().radius` (`R = 0.5rem = 8pt` default):

| Tier | Formula | Default (when `R = 8pt`) | Usage |
|---|---|---|---|
| Small (`xs/sm`) | `0.75 * R` | `6pt` | Segmented items, version pills, compact tags, checkboxes (`4pt` optical) |
| Control (`md`) | `1.0 * R` | `8pt` | Buttons, text fields, sidebar items, tooltips |
| Card (`lg`) | `1.5 * R` | `12pt` | Grouped cards, setting sections, mobile menu items |
| Overlay (`xl`) | `2.0 * R` | `16pt` | Popovers, dropdown menus, modal dialogs (`22pt` top radius on mobile `action_sheet`) |
| Pill / Circle | `9999pt` | `rounded_full` | Toggle switches, status dots, circular touch buttons, true pill chips/badges only |

- **Concentric inner radius**: `inner_radius = max(0, outer_radius - gap)`.
- **Borders & Focus Ring**: Hairline border `1pt`; focus ring `2pt` (`outline(px(2.0))`, outward `2pt` offset where supported) using `theme().ring`.

### 2.4 Typography Candidates (Size / Line-Height in pt)
- **Caption / Helper**: `12 / 18` (`text_xs`, metadata, hints, badges, shortcuts)
- **Body / Default Control**: `14 / 21` (`text_sm`, desktop body, buttons, inputs, list labels)
- **Section Title**: `16 / 24` (`text_base`, section headers, dialog titles, mobile body baseline)
- **Page / Window Title**: `22 / 30` (page headings)
- **CJK & Numeric Rules**:
  - Avoid ultra-thin font weights (`Normal`, `Medium`, `Semibold` only) for crisp CJK legibility.
  - Dynamic/comparable counters and progress percentages use `.tabular_nums()` and end-alignment (`text_right` / fixed trailing slot).
  - File paths, shortcuts, and logs use `mono_font()`.

### 2.5 Icon Scale
- **Unified optical sizes**: `16 / 18 / 20 / 24` pt (`24×24` SVG `viewBox` from `assets/icons/*.svg`, `stroke-width="1.9"`).
- Existing compact `12/14/15pt` icons inside `26/30pt` M1 wrappers remain supported until M3 component-height alignment.
- Every icon-only button requires a non-empty `accessibility_label`; tooltips supplement but never replace the accessible name.

---

## 3. Semantic Color Roles & 6-Theme Audit

### 3.1 Existing Workspace Theme Inventory (Audited)
All 7 `theme.json` manifests in the workspace (`Bento`, `Ramen`, `Sundae`, `Wonton`, `Baozi`, `Mango`, `Matcha`) and the 6 accent presets in `Bento/src/theme_accent.rs` (`matcha`, `sakura`, `ocean`, `amber`, `violet`, `slate`) were audited:

| Source | Base Keys (`light` & `dark`) | Extra Keys | Accent / Primary |
|---|---|---|---|
| `Bento/theme.json` | 31 keys (`background`..`scrim`) | — | `#1a73e8` / `#8ab4f8` |
| `Ramen`, `Sundae`, `Wonton`, `Baozi` | Same 31 keys as `Bento/theme.json` | — | `#1a73e8` / `#8ab4f8` |
| `Mango/theme.json` | Same 31 keys as `Bento/theme.json` | `reader-*`, `star-active`, `novel-*` | `#1a73e8` / `#8ab4f8` |
| `Matcha/theme.json` | Same 31 keys (Matcha green palette) | `reader-*`, `star-active`, `update-dot`, `novel-*` | `#16803c` / `#52c97a` |
| `theme_accent::ACCENT_PRESETS` (6) | Derives 21 core + optional `terminal*`/`reader*` keys over base `theme.json` | Leaves `success`/`warning`/`info`/`destructive`/`scrim` from base | 6 hues (`#16803c`, `#db2777`, `#2563eb`, `#d97706`, `#7c3aed`, `#475569`) |

> Note on "6 themes": In Bento M2, **both** the 6 base app themes (`Ramen`, `Sundae`, `Wonton`, `Baozi`, `Mango`, `Matcha` / `Bento` default) **and** the 6 `ACCENT_PRESETS` (`matcha`, `sakura`, `ocean`, `amber`, `violet`, `slate`) + custom `#RRGGBB` are tested in light & dark modes.

### 3.2 Semantic Color Role Mapping
Per `BENTO_2_MOTION_PLAN.md` §02, UI components consume semantic roles mapped onto existing `theme.json` keys (with explicit fallbacks where keys do not yet exist in legacy `theme.json` files):

| Semantic Role | Primary Token Source | Current Fallback / Derivation | Status / Gap |
|---|---|---|---|
| `surface/base` | `theme().background` | Direct | Present in all 6 themes |
| `surface/inset` | `theme().muted` (or `theme().sidebar`) | `muted` for recessed tracks/wells; `sidebar` for navigation rail | No standalone `surface-inset` key; `muted` works across all 6 themes |
| `surface/raised` | `theme().card` | Direct | Present in all 6 themes |
| `surface/overlay` | `theme().popover` (+ `color("scrim")` backdrop) | Direct | Present in all 6 themes |
| `control/rest` | `theme().background` / `theme().secondary` | Variant-dependent (`Primary` -> `primary`, `Secondary` -> `background`, `Ghost` -> transparent) | Present |
| `control/hover` | `theme().accent` / `theme().secondary` / `primary.opacity(0.9)` | Derived in `ui::button` / `ui::nav` | **Gap**: no dedicated `primary-hover` / `control-hover` key; M2 helper should compute contrast-safe hover/pressed tints from `Tokens` without raw hex |
| `control/pressed` | `theme().muted` / `primary.opacity(0.85)` | Derived + scale `P` | **Gap**: no dedicated `control-pressed` key |
| `control/selected` | `theme().accent` + `theme().accent_foreground` (border `theme().primary`) | Direct | Present in all 6 themes |
| `control/disabled` | `opacity(0.4)` on frame; `muted_foreground` for text | Opacity-based currently | **Gap**: verify ≥3:1 legibility of disabled labels in light & dark (`opacity(0.4)` on `#444746` may drop below 3:1; consider `muted_foreground.opacity(0.65)` or explicit `text/disabled` token) |
| `border/subtle` | `theme().border` | Direct | Present in all 6 themes |
| `border/strong` | `theme().input` | Direct (`input` is darker/stronger border than `border` in all 6 themes) | Present in all 6 themes |
| `border/focus` | `theme().ring` | Direct (`2pt` focus ring) | Present in all 6 themes |
| `text/primary` | `theme().foreground` (`card_foreground` / `popover_foreground`) | Direct | Present in all 6 themes |
| `text/secondary` | `theme().muted_foreground` | Direct | Present in all 6 themes |
| `text/disabled` | `theme().muted_foreground.opacity(0.55)` | **Missing key** in `theme.json` | Provide `text_disabled()` role helper + contrast check in M2 |
| `status/ok/{surface,foreground}` | Surface: `color("success").opacity(0.14)` · Fg: `color("success")` | Uses `success` token | **Gap**: `success-foreground` missing in `theme.json`; raw `success` text on `success.opacity(0.16)` must be contrast-checked across light/dark (and solid `status` buttons if ever used need `ReadableText` / `primary_foreground`) |
| `status/warn/{surface,foreground}` | Surface: `color("warning").opacity(0.14)` · Fg: `color("warning")` | Uses `warning` token | **Gap**: `warning-foreground` missing; verify `#b06000` (light) & `#fdd663` (dark) contrast |
| `status/bad/{surface,foreground}` | Surface: `theme().destructive.opacity(0.14)` · Fg: `theme().destructive` (solid: `destructive-foreground`) | Uses `destructive` / `destructive-foreground` | `destructive-foreground` present in all 6 themes; `bad` pill fg uses `destructive` |
| `status/info/{surface,foreground}` | Surface: `color("info").opacity(0.16)` · Fg: `color("info")` | Updated in M2 from `theme().primary` to `color("info")` | Guaranteed contrast across all 6 `ACCENT_PRESETS` (incl. `amber`) |
| `status/neutral/{surface,foreground}` | Surface: `theme().muted` · Fg: `theme().muted_foreground` | Direct | Present in all 6 themes |

### 3.3 Required Theme Parity Tests (for M2 Step 2)
- Verify all 31 required keys exist and parse in both `light` and `dark` across `Bento/theme.json`, all 6 `ACCENT_PRESETS` (via `build_tokens_with_accent`), custom hex (e.g. `#e11d48`, `#16803c`), and embedded app theme fixtures (no silent fallback to `theme().foreground` on missing semantic keys).
- Verify foreground/background WCAG contrast ratios (`≥4.5:1` body text, `≥3:1` large text / key borders / focus ring / status badges after alpha compositing) in both light and dark modes.

---

## 4. Motion 2.0 Contract

### 4.1 Legacy Constants (Preserved for Compatibility)
Keep existing public constants in `bento::ui` unchanged so downstream M1 code compiles identically:
- `MOTION_INSTANT_MS = 120.0`
- `MOTION_FAST_MS = 150.0`
- `MOTION_BASE_MS = 240.0`
- `MOTION_SLOW_MS = 360.0`

### 4.2 Motion 2.0 Semantic Presets (`Bento/src/motion.rs` target)

| Code | Preset | Duration / Timing | Curve / Mechanics | Target Properties | `reduce_motion()` Fallback |
|---|---|---|---|---|---|
| `I` | Instant | `0ms` | Immediate | Focus ring, disabled state, hit-test, a11y state, 1:1 drag tracking | Same (`0ms`) |
| `P` | Press | `80ms` down / `120ms` release | Ease-out / soft settle | Pressed wash; standalone buttons scale `0.97` (`0.95` icon buttons). Rows/inputs/window buttons do **not** scale | Wash only (`scale = 1.0`, `0ms`) |
| `H` | Hover | `120ms` | Ease-out | Pointer-only bg/fg wash (`hover:`). Never sticky on touch | Instant (`0ms`) |
| `G` | Glyph / Text Swap | `150ms` | Ease-in-out | Cross-fade icon/text inside fixed slot (zero width jump; screen reader announces new value) | Instant swap (`0ms`) |
| `S` | Selection | `180ms` | Ease-in-out | Single sliding indicator / switch thumb / tab pill, redirecting from current position; fade fallback if unmeasured | Instant move (`0ms`) |
| `O` | Overlay | `200ms` enter / `140ms` exit | Enter ease-out, exit ease-in | Opacity `0→1` + `4–8pt` slide from trigger edge (menus/popovers/sheets/toasts) or `0.97→1` centered (dialogs) + scrim fade | Instant show/hide (`0ms`) |
| `L` | Layout | `220ms` | Ease-in-out | One-shot local layout adjustment (setting expand, tag add/remove, breakpoint collapse). Never wraps continuous resize or `list()` scroll | Instant (`0ms`) |
| `N` | Navigation | `260ms` | Ease-out | Page fade + `≤8pt` directional slide (reversed on pop). Never double-scaled with `X` | Instant switch (`0ms`) |
| `X` | Shared Element | `300ms` | Ease-in-out | Continuous bounds/clip/radius transition only when both source & destination are mounted & visible | Falls back to `N` or `I` |
| `D` | Drag Release | `≤300ms` | Critically damped spring (velocity-driven) | 1:1 pointer tracking during drag; spring settle on release with zero sibling overshoot (`S` fallback if unsupported) | Instant snap (`0ms`) |
| `B` | Busy / Loop | `~1000ms` cycle | Linear / smooth pulse | Single spinner (`animate_spin`) or calm shimmer; stops immediately when offscreen, unfocused, completed, or unmounted | Static icon / explicit busy label |

### 4.3 Mandatory State Rules
1. **Commit business state immediately** on user activation; never wait for animations to finish before updating stores/storage. Cancel hover/press transients on pointer leave, blur, or capture cancel.
2. **Last-target-wins redirection**: Rapid repeated toggles redirect from the current animated value without queuing. Re-opening a closing overlay cancels pending teardown.
3. **Runtime `reduce_motion()`**: All duration/scale/motion bindings evaluate `reduce_motion()` reactively so toggling OS reduced motion immediately snaps in-flight transforms/loops to their final rest state.
4. **No per-frame signal churn**: Never write business `Signal`s every frame, never attach per-row clocks in `list()`, and avoid global `transition_all` on layout dimensions.
5. **Semantic overlay ownership**: `dialog()`, `menu()`, `popover()`, `tooltip()`, and `sheet()` own Escape/Back, scrim dismissal, and focus restoration to the trigger (or logical parent if unmounted).

---

## 5. Family Component Ledger (`Bento`)

> Template columns: `组件 ID / 导出名 / 使用页 / 变体 / 状态 / 负责人 / 证据 / 结论`
> M3 status: Full A–K component polish, Desktop Keymap foundation (`src/keymap.rs`), unified variant delegation, reactive Motion 2.0, and expanded Gallery + Headless verification complete (`已完成 M3` — backward-compatible public APIs preserved for M4 consumers).

### 5.1 `bento::ui` Component Inventory

| 组件 ID | 导出名 (`bento::ui::*`) | 使用页 / 场景 | 变体 | 状态 | 负责人 | 证据 | 结论 |
|---|---|---|---|---|---|---|---|
| A01 | `button`, `action`, `action_disabled`, `action_busy`, `action_sm`, `action_sm_disabled`, `action_lg`, `action_with_icon`, `ButtonKind` | 全家族工具栏/表单/弹窗按钮 | `Primary`, `Secondary`, `Ghost`, `Destructive`; `28pt` 紧凑 / `34pt` 标准 / `40pt` 强调 / 带图标 / 忙碌旋转槽 | Rest, Hover(`H`), Pressed(`P 0.97`), Focus, Disabled(`0.45`), Busy(`B` + `aria-busy`) | `@bento-m1` | `src/ui/button.rs`, `tests/bento_integration.rs`, `examples/component_gallery/app.rs` | 已完成 M3（统一 `build_action`、高度 `28/34/40`、忙碌内联槽锁宽） |
| A02 | `icon_action`, `icon_action_disabled`, `icon_action_with_tip`, `icon_action_spinning_with_tip`, `IconKind` | 工具栏/行内图标操作、刷新按钮 | `Primary`, `Secondary`, `ToolbarDanger`, `ToolbarLaunch`, `Launch`, `Subtle`, `Danger` | Rest, Hover(`H`), Pressed(`P 0.95`), Focus, Disabled, Spinning(`B`) | `@bento-m1` | `src/ui/button.rs`, `tests/bento_integration.rs` | 已完成 M3（无框 `Subtle`/`Danger` 确认前低强调、`26/30pt` 槽位、`14/16pt` 光学图标） |
| A03 | `external_link`, `external_link_button` | 关于弹窗仓库链接、下载 CTA、Gallery Popover | 行内下划线链接, `34pt` 按钮链接(`Primary`/`Secondary`) | Rest, Hover(`H`), Pressed, Focus(`I`), 零位移 | `@bento-m1` | `src/ui/button.rs`, `src/updater.rs`, `examples/component_gallery/app.rs` | 已完成 M3（`.underline().underline_offset(2pt)`、外链图标对齐） |
| A04 | `hint_tooltip` | 图标按钮、分段开关、标题栏提示 | 多行限宽(`260pt`) + 窗口避让(`8pt`)浮层 | Intent Delay(`400ms`), Enter/Exit(`O`), `is_reduced_motion()` 瞬切 | `@bento-m1` | `src/ui/button.rs` | 已完成 M3（`400ms` 悬停意图、响应式减弱） |
| A05 | `segmented_icon`, `segmented_icon_reactive`, `segmented_text_group`, `segmented_text_item`, `segmented_text_item_disabled` | 主题模式切换、关闭策略分段、视图切换 | 图标分段(`26×24pt`), 文本分段(`24pt`), 禁用跳过 | Rest, Hover, Pressed, Selected(`S 180ms`), Disabled(`0.45`), Focus | `@bento-m1` | `src/ui/button.rs`, `src/shell/title_bar.rs`, `src/ui/settings.rs` | 已完成 M3（同心内圆角 `6pt`、选中滑色 `S`） |
| B01 | `text_field`, `text_field_reactive`, `textarea`, `textarea_reactive` | 设置输入、脚本编辑、过滤框 | 单行(`34pt`), 多行(`96pt`), 响应式 label | Rest, Hover(`H`), Focus(`ring`), Disabled(`0.5`) | `@bento-m1` | `src/ui/input.rs`, `examples/component_gallery/app.rs` | 已完成 M3（`34pt` 高度、外焦点环、Hover/Focus 边界） |
| B02 | `search_input`, `search_input_reactive`, `search_input_with_submit`, `search_input_with_busy` | Ramen/Sundae/Mango/Matcha 主搜索 | 带清空按钮, 带 `on_submit`, 带忙碌指示器 | Empty, Typing, Clear(`G`), Busy(`B`), Submit(IME 安全) | `@bento-m1` | `src/ui/input.rs`, `tests/gallery_headless.rs` | 已完成 M3（固定 `26pt` 尾槽防止清空/忙碌跳位） |
| B03 | `tag_input` | 标签管理、规则过滤 | 行内可移除标签 + 输入框 + 退格删末项 | Empty, Tags(`each`), Add/Remove(`L`), Focus | `@bento-m1` | `src/ui/input.rs`, `examples/component_gallery/app.rs` | 已完成 M3（`Backspace` 删末项 + `L` 布局过渡） |
| B04 | `checkbox`, `checkbox_labeled` | 关闭提示记住选择、批量勾选 | 无标签, 静态/响应式标签 | Unchecked, Checked(`SVG check`), Indeterminate(`SVG minus`), Focus, Disabled | `@bento-m1` | `src/ui/input.rs`, `src/shell/tray.rs` | 已完成 M3（SVG 勾/横线 + `Swap 150ms` 显隐） |
| B05 | `radio_option`, `radio_option_labeled` | 关闭弹窗选项、关闭行为单选组 | 标题+副标题行 | Unselected, Selected(`S 180ms` 内点), Hover(`H`), Focus, 零按压缩放 | `@bento-m1` | `src/ui/input.rs`, `src/shell/tray.rs`, `src/ui/settings.rs` | 已完成 M3（内点 `S` 缩放/透明度过渡、整行无缩放） |
| B06 | `toggle_switch`, `toggle_switch_labeled`, `toggle_switch_reactive` | 标题栏开机自启、设置开关 | 带标签, 无标签, 响应式 a11y | Off, On(`S 180ms`), Focus, Disabled(`0.45`) | `@bento-m1` | `src/ui/input.rs`, `src/shell/title_bar.rs`, `src/ui/hotkey.rs` | 已完成 M3（响应式 `Selection 180ms` 轨/滑块，减弱瞬切） |
| B07 | `slider`, `slider_with_readout` | 阅读器字号/行高/间距设置 | 连续/步进单值滑块, 带等宽读数槽 | Rest, Hover(`H`), Dragging(`I`), FocusVisible, Mobile `44pt` 命中区 | `@bento-m1` | `src/ui/input.rs`, `examples/component_gallery/app.rs` | 已完成 M3（端到端读数槽 `.tabular_nums()`、响应式动效） |
| C01 | `hotkey_badge`, `hotkey_keycaps` | 快捷键展示胶囊与多键帽列 | 单胶囊, 等高 `+` 分隔键帽组 | Static(`I`), 整组可读屏标签 | `@bento-m1` | `src/ui/hotkey.rs`, `tests/bento_integration.rs` | 已完成 M3（等高 `22pt` 键帽、统一读屏名称） |
| C02 | `hotkey_editor`, `hotkey_editor_with_presets`, `DEFAULT_HOTKEY_PRESETS` | Ramen/Wonton 全局热键设置 | 默认预设(无 `F11`), 自定义预设 | Disabled, Registering(`B`), Registered, Conflict(`G`+图标), Invalid, Esc 撤销 | `@bento-m1` | `src/ui/hotkey.rs`, `tests/gallery_headless.rs` | 已完成 M3（状态图形+文本双编码、Esc 撤销草稿） |
| D01 | `styled_popover`, `styled_menu`, `styled_context_menu` | 右键菜单、筛选气泡、下拉菜单 | Popover, Trigger Menu, Context Menu (桌面/移动自适应) | Closed, Opening(`O 200ms`), Open, Closing(`O 140ms`), `is_reduced_motion()` 瞬切 | `@bento-m1` | `src/ui/menu.rs`, `examples/component_gallery/app.rs` | 已完成 M3（`2R` 浮层圆角、响应式开关与减弱瞬切） |
| D02 | `styled_menu_item`, `styled_menu_item_checked`, `styled_menu_item_with_shortcut`, `styled_menu_separator` | 菜单条目、勾选条目、快捷键三列条目、分割线 | 普通项, 三列(图标+标签+快捷键), 勾选项, 内缩分割线 | Rest, Hover(`H`), Focus, Pressed, Checked(`G`), Disabled | `@bento-m1` | `src/ui/menu.rs`, `tests/bento_integration.rs` | 已完成 M3（`Swap 150ms` 勾选、三列快捷键与移动 `48pt` 行高） |
| E01 | `sidebar_nav_item`, `sidebar_nav_item_reactive` | 桌面侧栏导航 | 图标(`16pt`)+标题+`.tabular_nums()` 计数徽章 | Rest, Hover(`H`), Selected(`S 180ms` `3pt` 指示条), Focus | `@bento-m1` | `src/ui/nav.rs`, `examples/component_gallery/app.rs` | 已完成 M3（`3pt` 指示条 `S` 过渡、零行缩放） |
| E02 | `bottom_nav_item` | 移动端底部导航项 | `52pt` 触控块 + 图标托底 + `99+` 徽章 | Rest, Selected(`S 180ms`), Pressed(`P 0.95`), Focus | `@bento-m1` | `src/ui/nav.rs`, `examples/component_gallery/app.rs` | 已完成 M3（`S` 胶囊过渡与等宽计数） |
| E03 | `filter_chip`, `filter_chip_with_count` | 发现页源筛选、预设芯片 | `28pt` 胶囊 + 高亮底色与描边 + 可选计数槽 | Rest, Hover(`H`), Pressed(`P 0.97`), Selected(`accent` + `primary` 描边), Focus | `@bento-m1` | `src/ui/nav.rs`, `tests/gallery_headless.rs` | 已完成 M3（选中高亮描边，无前置勾图标，可选 `.tabular_nums()` 计数槽） |
| F01 | `progress_bar`, `progress_bar_labeled`, `progress_bar_indeterminate` | 安装/下载/批量任务进度 | 确定进度, 带右对齐 `%` 读数, 未知脉冲(`B`) | Tracking(`H 120ms`), Reset(`I 0ms`), Indeterminate(`B`/减弱静态) | `@bento-m1` | `src/ui/progress.rs`, `examples/component_gallery/app.rs` | 已完成 M3（`H` 追随、`0` 瞬复与等宽读数） |
| G01 | `setting_row`, `setting_row_action`, `section_title_with_icon` | 全部应用设置页 | 自适应两栏设置行, 可点击操作行(`H`+右箭头), 图标分区标题 | Static / Hover(`H`) / Focus, 窄容器自动换行 | `@bento-m1` | `src/ui/settings.rs`, `examples/component_gallery/app.rs` | 已完成 M3（`min_w(220)` 自动折叠与可点设置行） |
| G02 | `accent_color_picker` | 主题强调色选择器 | 6 预设色样 + 默认芯片 + `#RRGGBB` 输入 | Preset Selected(`S`+色样内勾), Custom Input, Invalid Hex | `@bento-m1` | `src/ui/settings.rs`, `tests/bento_integration.rs` | 已完成 M3（色样内选中勾、对比度校验与 `S` 过渡） |
| G03 | `close_behavior_selector`, `close_behavior_radio_group`, `close_behavior_picker` | 设置页关闭行为选择器 | 3 段开关, 3 项方向键单选组, 宽窄自适应器 | Ask, Tray, Exit (实时响应 `bento_locale` + 方向键) | `@bento-m1` | `src/ui/settings.rs`, `tests/bento_integration.rs` | 已完成 M3（方向键支持 + 宽分段/窄列表自适应） |
| H01 | `action_sheet`, `ActionSheetItem`, `ActionSheetTone` | 移动端底部操作菜单 (Matcha/Mango) | `Normal`, `Primary`, `Destructive` + 取消钮 | Enter(`O 200ms`), Drag(`pan_values` 1:1 `I`), Release(`drag_release_spring D`), Cancel(Esc/Back/Scrim) | `@bento-m1` | `src/ui/sheet.rs`, `tests/gallery_headless.rs` | 已完成 M3（交互拖拽下滑关闭 + `D` 阻尼回弹 + 遮罩同步） |
| I01 | `card`, `card_interactive`, `interactive_card_border` | 分组卡片、封面/数据列表卡 | `1.5R` 静态卡片, 可点高亮卡 | Rest, Selected, Hover(`H`), Focus, 零网格缩放 | `@bento-m1` | `src/ui/surface/mod.rs`, `examples/component_gallery/app.rs` | 已完成 M3（`1.5R` 圆角与可点卡片） |
| I02 | `form_field`, `form_field_with_feedback`, `meta_row`, `section_header` | 表单项、带校验提示表单、两栏元数据、读屏标题 | 标签+控件(+说明+图标错误), 键+值, `Header` 角色 | Static / Error(`G`+`alert-circle`) | `@bento-m1` | `src/ui/surface/mod.rs`, `examples/component_gallery/app.rs` | 已完成 M3（图形+文本错误关联） |
| I03 | `divider`, `toolbar_separator` | 区域分割、工具栏分割 | `1pt` 水平分割线, `16pt` 垂直分割线 | Static(`I`) | `@bento-m1` | `src/ui/surface/mod.rs` | 已完成 M3（保持静止） |
| I04 | `status_badge`, `ValueTone` | 额度/状态/进度短标签 | `Ok`, `Warn`, `Bad`, `Info`, `Neutral` | Static / Reactive(`Swap 150ms` + 图形/圆点+`.tabular_nums()`) | `@bento-m1` | `src/ui/surface/mod.rs`, `src/theme_accent.rs` | 已完成 M3（5 语义图形+短词双编码、WCAG 对比通过） |
| I05 | `empty_state`, `empty_state_with_action`, `async_state_shell`, `async_state_shell_with_stale` | 空列表、异步加载/保留旧内容刷新/错误重试壳 | 空态(带图标/主操作), Loading/Stale-Refresh/Error(Retry)/Ready | Loading(`B`), Stale-Refresh(不闪白), Error(图标+重试), Ready | `@bento-m1` | `src/ui/surface/async_state.rs`, `tests/gallery_headless.rs` | 已完成 M3（图标空态按钮 + 保留旧内容刷新条） |
| I06 | `skeleton_bar`, `skeleton_block` | 列表/详情占位骨架 | 矩形块, 单行文本条 | Calm Pulse(`B`) / `is_reduced_motion()` 静态, `accessible(false)` | `@bento-m1` | `src/ui/surface/async_state.rs` | 已完成 M3（读屏隐藏 + 减弱静态） |
| I07 | `modal_dialog`, `confirm_dialog` | 删除/卸载/操作确认弹窗 | `2R` 居中弹窗, 平台按钮序(`Cancel/Confirm`)确认框 | Enter(`O 200ms` + 缩放/位移, 减弱瞬切), Esc/Scrim, 焦点归还 | `@bento-m1` | `src/ui/surface/overlay.rs`, `tests/gallery_headless.rs` | 已完成 M3（`2R` 圆角、响应式开关与平台序按钮） |
| I08 | `progress_modal_dialog`, `progress_modal_content` | 不可取消/可控的批量导入与校验进度弹窗 | 固定标题/阶段/`F01` 进度/取消位模板 | Enter(`O`), In-flight(`F01/B`) | `@bento-m1` | `src/ui/surface/overlay.rs`, `examples/component_gallery/app.rs` | 已完成 M3（结构化进度模态框内容模板） |
| I09 | `notice_toast`, `notice_toast_with_action` | 全局底部提示条 | 圆点/图标 + 文案 + 可选操作 + 关闭钮 | Enter(`O 200ms`), Hover 暂停超时, `LiveRegion::Polite` | `@bento-m1` | `src/ui/surface/mod.rs`, `src/shell/notice.rs` | 已完成 M3（同类合并 `×N`、悬停暂停、减弱瞬切） |
| J01 | `ALL_ICONS`, `by_name`, `svg_icon`, `svg_icon_by_name`, `brand_mark_svg`, `bento_brand_mark`, `png_data_uri`, `CachedTrayIcon` | 全部应用图标与品牌标 | 24×24 线框 SVG, 全彩品牌标, PNG 托盘图标 | Static / Color-tracked | `@bento-m1` | `src/ui/icons.rs`, `build.rs` | 已完成 M3（保持资源驱动零硬编码规范） |
| K03 | `table_header_bar`, `table_header_cell`, `table_row_shell` | 工作台/发现页虚拟表格与表头 | `ControlDensity` 行高(`36/28pt`), 右对齐等宽数字列 | Hover(`H`), Selected(`I`), 零行缩放/每行时钟 | `@bento-m1` | `src/ui/surface/mod.rs`, `examples/component_gallery/app.rs` | 已完成 M3（表头与虚拟行复用壳） |
| M00 | `color`, `radius`, `mono_font`, `focus_ring`, `SurfaceRole`, `ControlRole`, `BorderRole`, `TextRole`, `RadiusTier`, `TypeScale`, `ControlDensity`, `MOTION_*_MS` | `bento::ui` 共享样式底座 | 语义角色、同心圆角、密度与字号标尺 | Static / Reactive `theme()` | `@bento-m1` | `src/ui/mod.rs`, `src/theme_accent.rs` | 已完成 M3（M2 底座+M3 全控件消费） |

### 5.2 `bento::shell` / `keymap` / `responsive` / `updater` Inventory

| 组件 ID | 导出名 | 使用页 / 场景 | 变体 | 状态 | 负责人 | 证据 | 结论 |
|---|---|---|---|---|---|---|---|
| K01-WIN | `desktop_window`, `desktop_window_with_options`, `init_desktop_window*`, `DesktopWindowOptions`, `restore_and_focus_window`, `bind_reopen_handler`, `remember_window_placement*`, `save_window_placement`, `is_window_fullscreen`, `set_window_fullscreen`, `toggle_window_fullscreen`, `set_window_progress`, `clear_window_progress` | 全部桌面主窗口 | 隐藏标题栏主窗口, 静默启动到托盘, 任务栏进度 | Hidden, Normal, Minimized, Maximized, FullScreen | `@bento-m1` | `src/shell/window.rs`, `tests/bento_integration.rs` | 已通过 M1；M2 增加桌面 Keymap 规范 |
| K01-KEY | `bento::keymap`: `KeymapScope`, `KeymapAction`, `KeymapRegistry`, `DesktopKeymap`, `PersistedKeymap`, `bind_desktop_keymap`, `validate_desktop_shortcut`, `actions::*` | 桌面应用命令与快捷键注册表 | `Global` / `Page` / `Modal` 作用域；标准 5 动作(`app.settings`, `search.focus`, `app.refresh`, `navigation.back`, `window.fullscreen` `Alt+Enter`) | Validated(拒绝 `F11` 等保留键), Rebind/Conflict/Reset, JSON 持久化, `When::Auto` IME 保护, 录入/弹窗隔离 | `@bento-m1` | `src/keymap.rs`, `tests/gallery_headless.rs` | 已完成 M3（桌面 Keymap 底座就绪） |
| K01-TB | `title_bar_shell`, `title_bar_brand`, `title_bar_brand_clickable`, `about_icon_button`, `theme_mode_segmented`, `title_bar_right_with_theme`, `title_bar_autostart_toggle`, `ThemeMode` | 桌面自定义标题栏 | 静态/可点击品牌标, 更新红点, 3态主题切换, 自启开关 | Rest, Hover, Pressed, UpdateAvailable | `@bento-m1` | `src/shell/title_bar.rs`, `tests/bento_integration.rs` | 已完成 M3 |
| K01-TRAY | `bind_close_handler`, `close_behavior_submenu`, `autostart_menu_item`, `autostart_tray_item`, `confirm_close_dialog`, `CloseBehavior` | 系统托盘菜单与关闭询问弹窗 | Ask/Tray/Exit 子菜单与弹窗 | Open, Remembered, MinimizedToTray, Quit | `@bento-m1` | `src/shell/tray.rs`, `tests/bento_integration.rs` | 已完成 M3（`Header` 读屏角色 + `modal_dialog 2R` 层级） |
| K01-MOB | `mobile_top_bar`, `mobile_top_bar_with_below`, `mobile_touch_icon`, `floating_dock`, `floating_dock_item`, `mobile_aware_notice_overlay` | Mango / Matcha 移动端壳 | Edge-to-Edge 顶栏(+副行), 44pt 圆钮, 悬浮底栏(`99+`), 抬升通知层 | DockVisible, DockHidden(`translate_y` 200ms / `is_reduced_motion`), ActiveTab | `@bento-m1` | `src/shell/mobile.rs`, `tests/bento_integration.rs` | 已完成 M3 |
| K01-RESP | `SafeInsets`, `effective_safe_insets`, `ViewportClass`, `LayoutMetrics`, `bottom_scroll_clearance*`, `page_horizontal_padding` | 跨端响应式布局 | Compact / Medium / Expanded; Desktop / Mobile | Static geometry metrics | `@bento-m1` | `src/responsive.rs` | 已完成 M3 |
| K01-NTC | `NoticeCenter`, `NoticeTone`, `Notice` | 全局/局部浮层提示控制器 | `Info`, `Ok`, `Warn`, `Bad` | Active(`3s`/`6s` TTL), Repeat Coalesce(`×N`), Hover Pause, Dismissed | `@bento-m1` | `src/shell/notice.rs`, `tests/bento_integration.rs` | 已完成 M3（同类合并 + 悬停暂停计时） |
| I07-UPD | `about_dialog`, `about_dialog_with_tagline`, `AppMeta`, `UpdateStatus`, `ReleaseInfo`, `run_update_check`, `trigger_update_check` | 全部应用「关于与检查更新」弹窗 | 带/不带自定义标语 | Idle, Checking(`busy`), UpToDate, Available(ReleaseNotes), NoRelease, Error | `@bento-m1` | `src/updater.rs`, `tests/bento_integration.rs` | 已完成 M3（复用升级后的 `modal_dialog`/`meta_row`/`action_busy`） |
| N/A | `autostart`, `format`, `hotkey::bind_global_hotkey`, `i18n`, `notifications`, `shell::launcher`, `system_status`, `testing`, `theme_accent` | 底层基础设施（无 UI 绘制） | — | — | `@bento-m1` | `src/*.rs` | 已完成 M3 |

---

## 6. Standalone 3-Flow Component Gallery Spec (`Bento/examples/`)

Per `BENTO_2_MOTION_PLAN.md` §05, Bento M2 introduces a standalone gallery binary in `Bento/examples/component_gallery.rs` (never included in any downstream app menu) to freeze visual proportions, token pairings, focus rings, and Motion 2.0 curves before M3 component rollout.

### 6.1 Global Harness Controls (Replayable Fixture Matrix)
- **Theme Preset**: 6 base app themes (`Bento/Ramen`, `Sundae`, `Wonton`, `Baozi`, `Mango`, `Matcha`) + 6 `ACCENT_PRESETS` (`matcha`, `sakura`, `ocean`, `amber`, `violet`, `slate`) + custom hex
- **Appearance**: Light / Dark / System
- **Locale**: `zh-CN` / `en-US` (incl. long-copy stress strings)
- **Density**: Standard (`md`) / Compact (`sm`)
- **Motion Mode**: Normal / Simulated `reduce_motion`
- **State Simulators**: Normal / Busy / Error / Disabled / Keyboard-focus walkthrough

### 6.2 Three Prototype Flows & Motion Inventory

| Flow | Scenario | Key Controls Covered | Motion Inventory (Trigger → End State · Preset · Reduced) |
|---|---|---|---|
| **Flow 1: 工具工作台** | 侧栏 + 搜索 + 筛选 + 3 列虚拟表格(`list()`) + 进度条 + 右键菜单 + Toast | `E01`, `B02`, `E03`, `K03`, `F01`, `D01/D02`, `I09`, `A01/A02`, `I04` | 侧栏切换：`S` 单底板/侧条过渡(`180ms`) -> 减弱瞬间；搜索清空：`G` 按钮显隐(`150ms`) -> 瞬间；列表刷新：行静止(`I`)、数字右对齐等宽无跳动；进度条：`F01` 追随最新值(`240ms`) -> 瞬间；右键菜单：`O` 从触发角展开(`200ms/140ms`) -> 瞬间；Toast：`O` 滑入/滑出 -> 瞬间 |
| **Flow 2: 设置与确认** | 强调色样 + 开关 + 单选组 + 输入校验 + 快捷键录入 + 危险确认弹窗 | `G01`, `G02`, `G03`, `B01`, `B04`, `B05`, `B06`, `C01/C02`, `I07`, `I08` | 色样选框：`S` 选中环(`180ms`)、主题换色即时(`I`) -> 瞬间；开关：`S` 滑块移动(`180ms`) -> 瞬间；校验错误：`G` 提示显隐(`150ms`) -> 瞬间；快捷键冲突：`G` 状态徽标切换 -> 瞬间；确认弹窗：遮罩淡化 + `O` 卡片入场(`200ms/140ms`)，Esc/取消后焦点精确归还触发按钮 -> 瞬间 |
| **Flow 3: 阅读与移动** | 移动端顶栏 + 封面网格 + 详情跳转 + 悬浮底栏 + 章节 `action_sheet` + 阅读 HUD | `K01-MOB`, `E02`, `H01`, `B07`, `I05`, `I06`, `N`/`X` | 顶/底栏/HUD 显隐：悬浮底栏 `translate_y`(`200ms`) -> 减弱保持静止仅显隐；网格→详情：`N` 导航淡入+微位移(`260ms`) / 若后端支持稳定源目标则启用 `X`(`300ms`) -> 瞬间；`action_sheet`：`O` 底部升起+遮罩淡入(`200ms/140ms`) -> 瞬间；加载骨架：`B` 平静脉冲 -> 减弱静态 `muted` |

### 6.3 Verified NSH 0.12.0 API Constraints & Bento 2.4 Additions
- **Reactive `reduce_motion()`, Native Reduce Motion & Interrupted Motion**: `nsh_core::prelude::reduce_motion()` is a reactive `Memo<bool>`. NSH 0.12.0 natively honors OS Reduce Motion inside `LayoutAnimation` and `ShaderTransition` (`#8311`, `#8998`) and smoothly reverses/redirects interrupted springs, layout animations, style transitions, and shared elements in place. Always read `bento::motion::is_reduced_motion()` (`MotionPreference::{System, Full, Reduced}`) inside reactive closures so Bento's 3-state override and gallery simulation stay deterministic.
- **Reserved Keystrokes (`F11` Conflict) & Key Capture**: `nsh-core` reserves `F11` on Windows/Linux/Android (`on_key`/`key_label` panic on reserved keys). Bento presets stay `["alt+space", "ctrl+shift+space", "ctrl+alt+f"]`, and downstream desktop fullscreen keymaps must use a non-reserved shortcut (e.g. `Alt+Enter` or `Ctrl+Shift+F`). `shortcut_recorder_button` + `keymap_settings_card` reject reserved keys with localized feedback, isolate capture with `KeyCapture::All`, enforce exclusive recording across buttons, and exit cleanly on blur.
- **Platform Capabilities (`NSH 0.12.0`)**:
  - **TitleBar Padding (`#8994`)**: `TitleBar` horizontal padding now adds *into* window-button inset space; `title_bar_shell()` applies `.px(px(16.0))` directly on `base_title_bar()`.
  - **Android Display Cutouts in Sheet/Dialog (`#6556`) & Tray/Hotkey Focus**: Verify `bottom_sheet_surface_style` bottom padding on Android devices to prevent double cutout insets; Windows windows restored via tray or global shortcut now take keyboard focus by default (`activate={false}` opts out).
  - **Windows Reusable Installer (`ISSUE-018` / `ISSUE-019`)**: `reusable-release-windows.yml` defaults `nsh-version: v0.12.0`, adds `create-desktop-shortcut: false` (enforces `Flags: unchecked` on `desktopicon`), adds `Flags: runasoriginaluser` to `[Run]` post-install launches, and retains `CurUninstallStepChanged` for HKCU `Run` autostart cleanup alongside NSH 0.12.0's built-in running-app closer.
  - **Material You / System Accent & Font Scale**: `try_system_accent_color()`, `"system"` accent chip, `build_tokens_from_adaptive()`, and `apply_font_scale(Option<f32>)`.
  - **Native Sheets, Menus & Navigation**: `bottom_sheet` / `adaptive_popover_or_sheet` (`nsh_base::sheet()` with continuous scrim interpolation and predictive back), `.close_on_press_outside(true)` on menus/popovers, `horizontal_fading_scroll` (`fadingEdgeLength`), `page_scroll_body*` (`ISSUE-011`), `bind_aux_navigation` (`on_aux_click`), and `sliding_tab_strip` (`selection_spring`).
  - **Shared App Infrastructure**: `AppSettingsStore`, `desktop_app_bootstrap`, `CardGridSpec` (`ISSUE-003`), `about_panel_with_tagline` (`ISSUE-012`), `define_locale_bundle!`, and Cargo feature splits (`default = ["desktop", "mobile", "updater", "keymap", "tray", "autostart"]`).

### 6.4 M2 & M3 Exit Criteria
1. `Bento/DESIGN.md` complete with 6-theme semantic mapping, verified NSH 0.12.0 constraints, 3-Flow Motion Inventory, and full M3 A–K + Keymap Component Ledger. (`Done`)
2. Semantic role helpers + all-6-theme parity & WCAG contrast tests passing in `cargo test`. (`Done`)
3. Motion 2.0 preset module (`src/motion.rs`) + reactive `is_reduced_motion()` helpers passing unit & headless tests. (`Done`)
4. Full A–K component polish (`src/ui/*.rs`, `src/shell/*.rs`) + Desktop Keymap Foundation (`src/keymap.rs` with scopes, non-`F11` `Alt+Enter`, conflict rebind, reset, JSON persistence, `When::Auto` IME safety) implemented with zero breaking API changes. (`Done`)
5. Expanded `Bento/examples/component_gallery/` + `tests/gallery_headless.rs` passing across all 3 flows, 6 themes, `zh-CN`/`en-US`, long-copy stress, compact density, Desktop Keymap/IME/modal isolation, 10x rapid reversal, and runtime `reduce_motion()`. (`Done`)
6. Visual screenshot inspection on Windows (`cargo run --example component_gallery`, light/dark × normal/reduced) before final M5 tag/release. (`Pending manual visual sign-off`)
