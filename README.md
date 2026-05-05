# AstroDX Collection Helper

一个用于管理 AstroDX / maimai DX 本地谱面收藏的桌面工具。

它可以读取你的 AstroDX 数据目录，浏览谱面、管理收藏标签、快速给谱面打标签，并辅助导入新谱面或清理占空间的 `pv.mp4`。

## 下载与安装

前往 [GitHub Releases](https://github.com/Qihao0v0/strodx-collection-helper/releases) 下载最新版安装包：

- Windows 推荐下载 `AstroDX Collection Helper_版本号_x64-setup.exe`
- 也可以下载 `.msi` 安装包

安装后直接启动应用即可。

## 数据目录

首次打开时，点击 `Choose Data Directory`，选择你的 AstroDX 数据目录。

这个目录需要包含：

```text
levels/
collections/
```

典型结构类似：

```text
mai/
  levels/
    Future/
      maidata.txt
      track.mp3
      bg.jpg
  collections/
    01. maimai/
      manifest.json
```

如果选错目录，应用会提示找不到 `levels/` 或 `collections/`。

如果你使用的是 Android 版 AstroDX，谱面数据通常在类似下面的位置：

```text
/storage/emulated/0/Android/data/com.Reflektone.AstroDX/files/
```

这个 `files/` 目录下面一般会有 `levels/` 和 `collections/`。使用本工具时请选择或复制整个 `files/` 目录，而不是只选择里面的 `levels/` 或 `collections/`。

## 基本用法

### 浏览谱面

选择数据目录后，主界面会显示所有谱面。可以通过搜索框按谱面文件夹名、标题或艺术家搜索，也可以按难度筛选。

点击谱面卡片可以进入详情页，查看难度、BPM、谱师信息和当前标签。

### 管理标签

左侧 `Tags` 区域用于管理 collection：

- `New tag...` 输入名称后点击 `+` 创建标签。
- 点击某个标签可以只显示该标签下的谱面。
- 鼠标移到标签上，可以使用 `Rename` 重命名，或使用 `Delete` 删除标签。

删除标签只会删除对应的 collection，不会删除任何谱面文件。

### 给谱面添加或移除标签

进入谱面详情页后，在 `Tags` 区域输入标签名并点击 `Add`，即可把当前谱面加入该标签。

已有标签旁边的 `x` 可以把当前谱面从该标签中移除。

### Quick Tag 快速打标

如果你需要连续整理很多谱面，可以使用左侧的 `Quick Tag`：

1. 点击 `Quick Tag`。
2. 点击一个标签作为目标。
3. 回到谱面列表，直接点击谱面卡片。

在 Quick Tag 模式下：

- 点击没有该标签的谱面，会添加标签。
- 点击已经有该标签的谱面，会移除标签。
- 点击谱面不会进入详情页。

再次点击 `Quick Tag` 可以退出快速打标模式。

### 导入谱面

点击左侧 `Import`，可以选择：

- 一个包含 `maidata.txt` 的谱面文件夹。
- 一个或多个 `.adx` 文件。
- 一个或多个 `.zip` 文件。

导入时可以选择：

- 是否跳过 `pv.mp4`
- 是否覆盖已有谱面
- 是否导入后把这一批谱面统一加入一个或多个标签

`.adx` 本质上会按 AstroDX 谱面包处理；如果你有多个 `.adx/.zip` 谱面包，可以一次性多选导入。

### 清理 pv.mp4

点击左侧 `Clean pv.mp4` 可以扫描所有谱面目录中的 `pv.mp4`。

确认后可以批量删除这些文件，用于减少本地占用。

## 命令行工具

Release 附件中如果提供了 `astrox-cli.exe`，也可以用命令行操作同一份数据目录。

示例：

```powershell
astrox-cli.exe --data-dir .\mai list
astrox-cli.exe --data-dir .\mai search Future
astrox-cli.exe --data-dir .\mai tags
astrox-cli.exe --data-dir .\mai import ".\input\834_PANDORA PARADOXXX.adx" --auto-tag "Favorites"
astrox-cli.exe --data-dir .\mai tag Future --collection "01. maimai"
astrox-cli.exe --data-dir .\mai untag Future --collection "01. maimai"
astrox-cli.exe --data-dir .\mai cleanup-pv --scan-only
astrox-cli.exe --data-dir .\mai validate
```

其中 `--data-dir` 指向的也是包含 `levels/` 和 `collections/` 的目录。

## 保存机制

所有标签修改都是实时保存的，没有单独的保存按钮。

标签数据会写入：

```text
collections/<标签名>/manifest.json
```

只要操作成功，关闭应用后修改也会保留。

## 注意事项

- 建议在修改大量标签前备份你的 `collections/` 目录。
- 本工具只管理 collection/tag 和导入、清理辅助文件，不会主动修改已有谱面的 `maidata.txt`。
- 删除标签不会删除谱面。
- 清理 `pv.mp4` 会真实删除视频文件，请确认后再执行。

## 开发者

本项目使用：

- React + Vite
- Tauri 2
- Rust

本地开发：

```bash
pnpm install
npm run tauri -- dev
```

打包：

```bash
npm run tauri -- build
```
