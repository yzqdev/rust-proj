# nbt-studio（Tauri 复刻版）— 长期知识

## 架构约定

- **数据层与应用层分离**：`src-tauri/crates/fnbt` 是独立的纯数据库（无 Tauri 依赖，可单测）；应用状态、节点寻址、撤销栈在 `src-tauri/src/model.rs` + `commands.rs`。
- **节点身份 = 路径**：前端用 `PathSeg`（Name(String) | Index(usize) | Chunk{x,z}）数组寻址，不用节点 id。serde 用 `#[serde(untagged)]`，前端按 `string | number | {x,z}` 传参。
- **撤销 = 快照式**：每次编辑记录 `{path, before, after}`（整个子树克隆），undo/redo 即恢复快照。C# 的对象引用保持（SetEqualTo 测试里的 AreSame）在本架构下由"就地更新"等价实现：compound 子项按 name+type 匹配保留、list 按索引更新。
- **C# 移植语义基线**：MAINTENANCE-REPORT 的 9 个 Critical/High 修复全部保留——512 层深度限制、字符串长度前缀按无符号 u16（BE，小端文件同样）、字符串 >65535 写入报错、region 原子保存（temp+rename）、外部 chunk（压缩字节高位）原字节保留、NbtWriter offset+count 语义、EndCompound 可关闭根复合。
- **小端（Bedrock）**：所有数值原语 LE，但字符串长度前缀恒 BE（读写两侧一致）。
- **NbtFile 根**：根 tag 名存 `NbtFile.root_name`（Rust 版），不进 tag 树；区域文档的 chunk NBT 根恒为 compound。

## 本机构建

- `CARGO_TARGET_DIR=F:/deps/cargo-target`（全局共享）。
- `pnpm tauri build --no-bundle` → `F:/deps/cargo-target/release/nbt-studio.exe`。
- fnbt 测试：`cargo test -p fnbt`（在 src-tauri 下）。

## UI 布局约定（第二轮对齐，响应用户布局批评）

- **树占满主区域**：原版无右侧详情面板；复刻版已移除，操作走右键上下文菜单（原版主交互）+菜单栏 Edit 子菜单；节点信息并入状态栏。
- **节点文本规格**（第一轮已定）：`名称: 值`（标量）、`名称: [N entries]`（compound）、`名称: [N int]`（list，元素类型小写+单复数）；未命名根用文件名作标签。
- **密度规格**：树行高 20px、字体 12px、图标 12px、菜单栏 34px 无下拉箭头、工具栏为纯图标小按钮（tooltip 提示）。
- **展开钮**：CSS 伪造 WinForms +/- 方框（el-tree caret svg 隐藏 + ::after 内容随 is-expanded 切换，叶子无框）。
- **右键菜单路由**：Folder/File 导航节点无菜单项；Chunk 走 region 操作；多选勾选 >1 时置顶批量项。
