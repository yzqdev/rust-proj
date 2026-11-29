# 打包与发布 Tauri 应用

## 适用场景

- 生成 Windows/macOS/Linux 安装包。
- 配置 Windows/macOS 签名与公证。
- 实现自动更新与 CI 发布。

## 执行步骤

1. 阅读 `.agents/skills/tauri-release/SKILL.md`。
2. 确认版本号一致：

   - `package.json`
   - `src-tauri/tauri.conf.json`
   - `src-tauri/Cargo.toml`

3. 检查图标与资源：

   ```powershell
   pnpm tauri icon .\app-icon.png
   ```

   确认 `bundle.icon`、`bundle.resources`、`bundle.externalBin`。

4. 先验证 Release 编译：

   ```powershell
   pnpm tauri build --no-bundle
   ```

5. 生成安装包：

   ```powershell
   pnpm tauri build --bundles nsis
   ```

6. 按平台配置签名：

   - Windows：证书指纹或 `signCommand`。
   - macOS：Developer ID、hardened runtime、公证凭据。
   - Linux：依赖与 AppImage/deb 配置。

7. 自动更新：

   - 生成密钥，公钥写入 `plugins.updater.pubkey`。
   - 设置 `createUpdaterArtifacts`。
   - 构建时注入 `TAURI_SIGNING_PRIVATE_KEY`。
   - 上传产物与更新清单，确认签名与版本。

8. 在干净环境安装、启动、卸载验证；跨平台在目标系统或 CI 验证。
9. 发布说明记录变更、已知问题与回滚方式。

## 完成标准

- 安装包可安装、启动、卸载。
- 签名验证通过（按平台要求）。
- 自动更新能从旧版本升级到新版本。
- 版本号与更新清单一致。
- 凭据没有写入仓库。

## 输出

说明：产物路径、签名状态、平台覆盖、更新配置、验证结果、未完成事项（如缺少证书/Apple 账号）。
