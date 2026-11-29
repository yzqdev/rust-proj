# BlueCatKoKo · Tauri 版

抖音 / 快手短视频解析与无水印下载器，复刻 `BlueCatKoKo.Ui.Reactor`（WinUI 3 / Reactor）的功能，技术栈改为 **Tauri 2 + Rust + Vue 3 + TypeScript + Element Plus**。

## 功能

- 解析抖音 / 快手分享链接（短链接、分享文案、图文均可）
- 抖音去水印：`playwm → play`、`720p → 1080p`
- 展示封面、作者头像、文案、话题标签与互动数据
- 内嵌播放预览、复制链接、浏览器打开原片 / 封面
- 流式下载并实时显示进度，支持取消；文件已存在时给出提示
- 设置页：应用信息、下载目录、窗口置顶（配置持久化到应用配置目录）
- 系统托盘常驻：关闭窗口最小化到托盘，托盘菜单可显示主窗口或退出

## 技术结构

```text
bluecat-koko/
├── src/                      # Vue 3 前端
│   ├── api.ts                # invoke 封装与 DTO
│   ├── state.ts              # 配置状态与格式化工具
│   ├── views/                # HomeView / SettingsView / AboutView
│   ├── App.vue               # 顶部导航外壳
│   └── styles.css            # 设计令牌与布局
└── src-tauri/
    ├── src/lib.rs            # Builder、插件、托盘、关闭到托盘
    ├── src/commands.rs       # Tauri 命令
    ├── src/config.rs         # 配置读写
    ├── src/models.rs         # VideoInfo / DownloadProgress
    └── src/services/         # douyin / kuai_shou / download
```

解析与下载全部在 Rust 侧完成（`reqwest` 共享 Cookie 客户端、流式写入、`download-progress` 事件），前端只负责展示与交互。

## 开发

```powershell
pnpm install
pnpm tauri dev
```

## 构建

```powershell
pnpm tauri build
```

## 说明与已知限制

- 配置文件保存在系统应用配置目录（`com.bluecatkoko.app/config.json`），默认下载目录为系统「下载」下的 `BlueCatKoKo`。
- 视频预览使用 WebView 的 `<video>`。若平台 CDN 校验 Referer 导致无法直接播放，可用「原片」在浏览器中打开；下载不受影响。
- 抖音首次请求可能命中风控校验页，程序会自动重试一次并复用 `ttwid` Cookie。
- 仅供个人学习收藏，请尊重原作者版权。
