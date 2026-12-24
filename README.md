# Tessoa for Win顺

用 Win顺 找回 Tessoa 已打开的标签页，或把搜索到的文件夹和文件交给 Tessoa 打开、定位。想让 Win顺 每次都用 Tessoa？装好插件后直接看下方的**场景三**。

**[下载最新安装包](https://github.com/Tessoa/WinShun.Plugin.Tessoa/releases/latest)**　·　[报告问题](https://github.com/Tessoa/WinShun.Plugin.Tessoa/issues)　·　[Win顺 插件文档](https://github.com/LingCore/WinShun/blob/main/docs/plugins.md)

## 安装

适用于 Windows x64、[Win顺 0.99.24](https://github.com/LingCore/WinShun/releases/latest) 及以上和 Tessoa 0.31.2 及以上。无需安装 Rust、Python 或单独的运行库。

1. 从 Releases 下载 `tessoa.winshun-版本号.wsplugin`，保留文件原样，无需解压。
2. 打开 **Win顺 → 设置 → 插件 → 已安装 → 添加插件 → 压缩包（.zip / .wsplugin）**，选择刚下载的文件。也可以把它直接拖到「已安装」页。
3. 确认来源和权限，打开 **Tessoa** 插件开关。包中包含 Windows 原生程序，Win顺 可能显示未审核原生插件提示。
4. 在 Tessoa 打开一个文件夹。呼出 Win顺，输入 `ttab` 并按空格，看到刚才的文件夹即可。

使用便携版 Tessoa 时，可在插件设置中指定本机的 `tessoa.exe`。详见[安装指南和常见问题](docs/安装指南.md)。

也可以在 Win顺 的 **设置 → 插件 → 插件库** 搜索 `Tessoa`。如果还没有搜到，请用上面的压缩包安装。两种安装方式使用同一插件 ID `tessoa.winshun`。插件库收录后，在 **设置 → 常规 → 更新** 开启「自动更新插件」，已从压缩包安装的用户无需重装。新版本需要更多权限时，Win顺 会请你确认。也可以下载新版安装包手动覆盖安装。

## 三个常用场景

默认**连按两下 Ctrl** 呼出 Win顺。下面的关键词都输入到 **Win顺 主搜索框**。前两个场景装好插件就能用，第三个场景只需配置一次。

### 场景一　切回已经打开的标签页

1. 在 Tessoa 打开「项目资料」文件夹，再切到另一个标签页。
2. 呼出 Win顺，输入 `ttab 项目资料`。关键词和目录名之间留一个空格。
3. 根据窗口编号、分屏状态和完整路径选中目标，按 **Enter** 切回原标签页。按 **Ctrl+Enter** 可复制路径。

只输入 `ttab` 或 `tessoa` 再按空格，会列出所有窗口中有实际目录的标签页。输入 `ttab 项目 设计` 可筛选完整路径中同时包含两个词的标签页，英文字母忽略大小写。

### 场景二　用 Tessoa 打开某个搜索结果

在 Win顺 里直接搜索文件夹名或文件名，无需输入关键词。右键单个结果，按需要选择操作。

| 选中的结果 | 让 Tessoa 打开或定位 | 想在当前页操作 |
| --- | --- | --- |
| 文件夹 | 用 Tessoa 打开文件夹 | 在 Tessoa 当前标签页打开 |
| 文件 | 在 Tessoa 中定位文件 | 在 Tessoa 当前标签页定位 |

定位文件会打开它所在的文件夹并选中它。当前页指最靠前的 Tessoa 主窗口的活动标签页，使用前先切到一个实际文件夹。

手里已有完整路径时，也可以输入 `tessoa D:\项目 资料` 或在 `tessoa ` 后粘贴文件路径。选中「打开文件夹或定位文件」，按 **Enter** 打开或定位，按 **Ctrl+Enter** 在当前页操作。

### 场景三　让 Win顺 默认用 Tessoa 打开文件夹、定位文件

配置后，普通搜索结果里的文件夹按 **Enter** 就能用 Tessoa 打开，文件按 **Ctrl+Enter** 就能在 Tessoa 中定位。这个设置只影响 Win顺，不会改变 Windows 的默认程序。

1. 先启动 Tessoa。右键系统托盘的 Win顺 图标，进入 **设置 → 系统整合 → 文件管理器**。在「用哪个文件管理器打开文件夹」一栏选择 **其他（自定义）**，下方会出现「其他文件管理器的命令」。保留这个设置窗口。
2. 呼出 Win顺 主搜索框，输入 `tsetup` **再按空格**。选中 **复制「打开文件夹」命令**，按 **Enter**。回到设置，把第一条命令用 **Ctrl+V** 粘贴到 **打开文件夹**，点输入框外保存。
3. 再次呼出 Win顺，输入 `tsetup` 并按空格。选中 **复制「打开所在位置」命令**，按 **Enter**。回到设置，粘贴到 **打开所在位置（选中文件）**，点输入框外保存。

**每复制一条就先粘贴，再复制下一条。** 如果输入框里已有内容，先按 **Ctrl+A** 全选再粘贴。`tsetup` 只负责复制命令。请保留完整的程序路径、引号和 `{path}`，Win顺 执行命令时会自动填入目标路径。

| 设置中的输入框 | 粘贴后应有的结尾 | 用普通搜索结果验证 |
| --- | --- | --- |
| 打开文件夹 | `--open-window={path}` | 选中文件夹按 **Enter**，Tessoa 打开该目录 |
| 打开所在位置（选中文件） | `--reveal-window={path}` | 选中文件按 **Ctrl+Enter**，Tessoa 打开父目录并选中该文件 |

在普通文件结果上直接按 **Enter** 仍会用关联程序打开文件。需要指定当前标签页时，请用场景二的右键菜单。

移动便携版后，请更新插件中的程序路径，再用 `tsetup` 重新填写两栏。想恢复原设置，在同一页选回之前的文件管理器即可。卸载插件不会清除已粘贴的命令。完整命令示例和排查方法见[安装指南](docs/安装指南.md)。

## 与内置集成的区别

本插件可在上述正式版上独立使用。Win顺 的内置文件管理器列表、从 Tessoa 呼出搜索后自动回到来源页、对话框里的 Ctrl+G、自动跟随和搜索栏由 Win顺 本体控制。详见 [Win顺 #857](https://github.com/LingCore/WinShun/pull/857)。插件不会抢占全局热键或自动确认打开、保存。

## 权限与排查

- `ui` 用于识别 Tessoa 主窗口。插件通过[公开查询接口](https://github.com/Tessoa/Listary.FileAppPlugin.Tessoa/blob/main/docs/launcher-integration.zh-CN.md)读取当前打开的目录，跳过文件选择器。
- `files:read` 用于检查本机程序版本、所选路径是否存在以及文件类型。插件不读取文件正文，不扫描磁盘。
- `processes` 让 Win顺 按用户指令启动 Tessoa。搜索时只返回候选项，打开和复制由 Win顺 执行。
- 插件按需启动，空闲 120 秒后允许宿主退出它。设置由 Win顺 保存。插件不写入 Tessoa 配置，不另存目录列表，不上传数据。指定网络共享时，Windows 可能需要连接对应共享以验证路径。
- 查不到标签页时，请确认 Tessoa 已打开真实目录，两个软件都使用普通权限。看不到右键项时，请只选择主搜索框中的单个文件或文件夹。若按下快捷键没有打开目标，确认文件仍存在且能访问。

## 开发

[v0.1.0 安装包](https://github.com/Tessoa/WinShun.Plugin.Tessoa/releases/tag/v0.1.0) 对应 [v0.1.0 源码](https://github.com/Tessoa/WinShun.Plugin.Tessoa/tree/v0.1.0)（提交 [`00ff69a`](https://github.com/Tessoa/WinShun.Plugin.Tessoa/commit/00ff69ac20bbfecb5b6930ade4de7e9a44299dd2)）。构建这个版本时请先检出该标签。

Windows x64 需要 Rust MSVC 工具链、Visual Studio C++ 生成工具和 Python 3.10+。在仓库根目录运行以下命令。

```powershell
cargo test --locked
cargo clippy --locked --all-targets -- -D warnings
python tools/package.py
python tools/smoke.py
```

`dist` 目录生成安装包和 `SHA256SUMS.txt`。冒烟测试只检查 JSON-RPC 返回的动作，不执行它们。需要联调时先启动 Tessoa，再运行 `python tools/smoke.py --live`。

代码采用 [MIT 许可证](LICENSE)。图标来自 [Tessoa 的 Listary 插件](https://github.com/Tessoa/Listary.FileAppPlugin.Tessoa)，安装包附第三方许可证。
