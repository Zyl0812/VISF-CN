# VISF-CN（简体中文汉化版）

基于 [`fxceless/VISF`](https://github.com/fxceless/VISF)（v0.1.25-wip）维护的**简体中文完整本地化版本**，适用于 LARP / LMB / VODKA 运行环境下的原生角色动作与交互扩展模组。

## 主要变更

- **全界面简体中文化**：涵盖暂停菜单「模组设置」、键鼠/手柄按键绑定菜单、原生选择弹窗、底部按键提示、场景镜头与状态提示、手机扩展应用与对话文本、全部 15 个 `.panim` 动作包清单（`pack.json`）及配套资源补丁工具 GUI。
- **中文标签兼容修复**：同步适配动作包解析与语音情绪分类逻辑，确保中文化 `pack.json` 标签与原版运行逻辑完全一致。
- **新增持久化推送开关**：在 **ESC → 模组设置 → 亲密互动 →「Fappages 客人预约推送」** 中支持三态切换（`打开` / `只关闭弹窗（默认，保留手机手动接单）` / `关闭`），设置自动保存至 `mods.ini`。

---

## 安装方式

> [!WARNING]
> **请勿使用上游 `BBC Mod Manager` 覆盖安装**，否则会将中文版替换为上游英文构建。请直接从本仓库 **[Releases](https://github.com/Zyl0812/VISF-CN/releases)** 下载预编译包，或从本仓库源码编译。

### 方式一：下载预编译包（推荐，无需 Rust 环境）

1. 前往 **[Releases](https://github.com/Zyl0812/VISF-CN/releases)** 下载最新版 **`VISF-CN-v0.1.25.zip`**（内含通用加载器 `xinput1_4.dll`、核心本体 `bbc_mods.dll`（内置中文「模组设置」界面）以及全部 15 个已汉化动作包）。
2. 按运行器目录结构解压部署：
   - **LARP / LMB（含 `bin\larp.exe`）：**
     直接解压到运行器根目录，确保文件路径如下（不要覆盖 `larp.exe`）：
     ```text
     <运行器根目录>\bin\xinput1_4.dll
     <运行器根目录>\bin\bbc_mods.dll
     <运行器根目录>\mods\intimacy\packs\<动作包目录>\...
     ```
   - **VODKA（扁平目录，含 `vodka.exe`）：**
     将压缩包内 `bin\` 下的两个 DLL 放到 `vodka.exe` 同级目录，动作包放到同级 `mods\` 目录：
     ```text
     <VODKA根目录>\xinput1_4.dll
     <VODKA根目录>\bbc_mods.dll
     <VODKA根目录>\mods\intimacy\packs\<动作包目录>\...
     ```
3. **可选资源补丁（同 Release 页面下载中文 GUI 工具）：**
   - `Pester-UI-Patcher.exe`：修补手机扩展应用的头像与图标槽位（自动备份原文件，支持一键还原）。
   - `Mandy-Areola-Patcher.exe`：修补配套角色贴图（自动备份原文件，支持一键还原）。
4. 启动游戏，按 **ESC → 模组设置 → 亲密互动**，打开 **「亲密互动框架」**（或在 `mods.ini` 中设置 `intimacy.enabled = 1`）。

### 方式二：从源码编译安装（需 Rust 工具链）

```powershell
# 编译通用加载器与核心本体
cargo build --release --manifest-path loader/Cargo.toml
cargo build --release --manifest-path payload/Cargo.toml

# 部署产物：
# loader/target/release/xinput1_4.dll -> LARP/LMB 的 bin\ 目录 或 VODKA 根目录
# payload/target/release/bbc_mods.dll -> LARP/LMB 的 bin\ 目录 或 VODKA 根目录
# packs\*                             -> <运行器根目录>\mods\intimacy\packs\*

# （可选）编译中文 GUI 补丁工具
cargo build --release --manifest-path tools/pester-ui-patcher/Cargo.toml
cargo build --release --manifest-path tools/mandy-areola-patcher/Cargo.toml
```

---

## 常用快捷键（可在「模组设置」或 `intimacy-keys.ini` 自定义）

| 功能 | 键盘默认 | 手柄默认 |
| --- | --- | --- |
| 打开互动菜单 | `F7`（VODKA 安全预设为 `F5`） | 原生提示键 / 自定义 |
| 快速开始 | `F8` | `LB + 方向键上` |
| 切换上/下一动作阶段 | `[` / `]` 或 `PageDown` / `PageUp` | `LB + 方向键左 / 右` |
| 切换上/下一动作包 | `Delete` / `\` 或 `Insert` | `LB + A` / `LB + X` |
| 播放速度加/减 | `+` / `-` | `LB + 方向键上 / 下` |
| 切换场景镜头 | `F6` | `LB + RB` |
| 镜头旋转与缩放 | 鼠标移动 + 滚轮（或 `I/J/K/L` + `O/P`） | 右摇杆 + `LT / RT` |
| 切换服装状态 | `F9` | `LB + Y` |
| 场景位置微调 / 重置 | 小键盘 `4/6/8/2/7/9`、`0` 切目标、`5` 重置 | 按住 `RB` + 摇杆/方向键，`RB + L3` 重置 |
| 结束场景 | `Backspace` 或 `F10` | `LB + B` |

---

## 兼容性与配置文件

- **独立版说明**：本仓库编译出的 `bbc_mods.dll` 仅包含暂停菜单「模组设置」与本模组本体。如之前安装过多模组整合版 `bbc_mods.dll`，替换前建议先备份原文件。
- **插件共存**：独立 `.asi` 插件（如 `mods\vi-char-swap.asi`）可正常共存。
- **配置文件位置**：
  - `mods.ini`：保存「模组设置」中的开关与持久化选项（位于运行器根目录）。
  - `intimacy-keys.ini`：保存键鼠与手柄按键预设及自定义按键（位于运行器根目录）。

## 测试与验证

```powershell
cargo test --manifest-path Cargo.toml
cargo test --lib --manifest-path mods/intimacy/Cargo.toml
cargo test --manifest-path tools/mandy-areola-patcher/Cargo.toml
cargo test --manifest-path tools/pester-ui-patcher/Cargo.toml
```

## 许可协议

遵循上游仓库的 [GPL-3.0-or-later](LICENSE) 开源协议。
