# 资源与许可说明

## 原版 Starward

- 原项目路径：`F:\tools\Starward`，MIT License，Copyright (c) 2023 Scighost。
- 许可证副本：`docs/ORIGINAL-STARWARD-LICENSE.txt`。
- 新项目中使用了原项目 `src/Starward/logo.ico` 作为应用图标；使用官方 README 中的截图作为 UI 参考（参考文件位于 `.ai-workspace/references/`，不进入正式资源包）。
- 原项目 README 还引用第三方库和资源；具体见原项目 `docs/ThirdParty.md`。

## 新项目资源

- 当前正式资源：
  - `src-tauri/icons/icon.ico`（来自原项目 logo.ico）。
  - `src/assets/games/*.jpg`（来自 `Starward.Assets 0.6.5` 中的原版游戏图标）。
  - `src/assets/logo.png`（来自 `Starward.Assets 0.6.5` 的 logo）。
  - `src/assets/gacha/*.png`（来自 `Starward.Assets 0.6.5` 的稀有度背景/边框）。
  - `src/assets/fonts/SegoeFluentIcons.ttf`（来自 `Starward.Assets 0.6.5`，© Microsoft Corporation）。
- 这些资源从 NuGet 官方包下载并提取到 `.ai-workspace/extracted/starward-assets-0.6.5/`，仅复制所需文件进入正式资源目录。
- 其他视觉元素目前由 CSS/SVG/Unicode 近似，未引入更多原版 NuGet 资源。
- 后续若从 `Starward.Assets` 或其他原项目依赖中提取图片/字体，必须在此文件补充来源、许可与版权声明。

## 注意事项

- 不覆盖原版 Starward 配置、数据库和用户数据。
- 参考截图只用于 UI 对照，不作为产品内背景或宣传图。
