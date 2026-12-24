# Tessoa for Win顺

在 Win顺 里输入 `tessoa` 再按空格，就能搜索所有 Tessoa 窗口的标签页和分屏。按 **Enter** 切到原来的那一页，即使两个标签页打开了同一个目录，也能按窗口和标签编号分别定位。

**[下载最新安装包](https://github.com/Tessoa/WinShun.Plugin.Tessoa/releases/latest)**　·　[报告问题](https://github.com/Tessoa/WinShun.Plugin.Tessoa/issues)　·　[Win顺 插件文档](https://github.com/LingCore/WinShun/blob/main/docs/plugins.md)

## 安装

适用于 Windows x64、[Win顺 0.99.24](https://github.com/LingCore/WinShun/releases/latest) 及以上和 Tessoa 0.31.2 及以上。无需安装 Rust、Python 或单独的运行库。

1. 从 Releases 下载 `tessoa.winshun-版本号.wsplugin`，保留文件原样，无需解压。
2. 打开 **Win顺 → 设置 → 插件 → 已安装 → 添加插件 → 压缩包（.zip / .wsplugin）**，选择刚下载的文件。也可以把它直接拖到「已安装」页。
3. 确认来源和权限，打开 **Tessoa** 插件开关。包中包含 Windows 原生程序，Win顺 可能显示未审核原生插件提示。
4. 在 Tessoa 打开一个文件夹。呼出 Win顺，输入 `ttab` 并按空格，看到刚才的文件夹即可。

使用便携版 Tessoa 时，可在插件设置中指定本机的 `tessoa.exe`。详见[安装指南和常见问题](docs/安装指南.md)。

也可以在 Win顺 的 **设置 → 插件 → 插件库** 搜索 `Tessoa`。如果还没有搜到，请用上面的压缩包安装。两种安装方式使用同一插件 ID `tessoa.winshun`。插件库收录后，在 **设置 → 常规 → 更新** 开启「自动更新插件」，已从压缩包安装的用户无需重装。新版本需要更多权限时，Win顺 会请你确认。也可以下载新版安装包手动覆盖安装。

## 日常操作

| 在 Win顺 里做什么 | 结果 |
| --- | --- |
| 输入 `tessoa ` 或 `ttab ` | 列出所有窗口中有实际目录的标签页，标出当前页、其他分屏和后台页 |
| 输入 `ttab 项目 设计` | 在完整路径中匹配两个词。英文忽略大小写 |
| 在标签页结果上按 Enter | 切换到该窗口的指定标签页 |
| 在标签页结果上按 Ctrl+Enter | 复制目录完整路径 |
| 输入 `tessoa D:\项目 资料` 或粘贴文件的完整路径 | Enter 打开目录或定位并选中文件，Ctrl+Enter 在当前标签页中操作 |
| 右键单个文件夹或文件搜索结果 | 选择用 Tessoa 打开文件夹、定位文件，或在当前标签页执行同一操作 |

“当前标签页”取最靠前的 Tessoa 主窗口的活动页。当前是主页等虚拟页面时，插件会提示先切到文件夹。标签页在搜索后已关闭或改了目录，请重新搜索。插件设置中可以隐藏当前标签页右键项。

## 让 Win顺 默认用 Tessoa 打开文件夹

这一步可选。输入 `tsetup` 再按空格，插件会生成适用于本机安装位置的两条命令。

1. 在第一条上按 Enter 复制。到 **设置 → 系统整合 → 文件管理器** 选择 **其他（自定义）**，粘贴到 **打开文件夹**。
2. 再用 `tsetup` 复制第二条，粘贴到 **打开所在位置（选中文件）**。

插件不会自动修改 Win顺 的设置。移动便携版后请重新复制两条命令。卸载插件不会清除已粘贴的命令。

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
