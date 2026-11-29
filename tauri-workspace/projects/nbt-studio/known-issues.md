# nbt-studio（Tauri 复刻版）— 已知坑

## 2026-11-29 C#→Rust 移植过程中的行为对齐坑

- 现象：`StringReader`/SNBT 解析在 C# 里按 UTF-16 char 游标；整数后缀（1b/2s/40000b）溢出时 C# 抛 OverflowException 后降级为 String tag。
- 解决：Rust 侧用 `Vec<char>` 游标；整型解析用 `i8/i16/i32::parse` 失败后落到 SpecialCase → String，不能 `as i8` 截断（会静默回绕）。

### 2026-11-29 Rust 递归解析器在默认测试线程上栈溢出（512 层合法深度）

- 现象：600 层嵌套 NBT 的深度限制测试在 debug 构建下 `STATUS_STACK_OVERFLOW`，深度检查还没触发就先爆栈。
- 原因：debug 构建递归帧很大，512 层 × 数 KB > 默认 1MB 测试线程栈。
- 解决：深递归测试包在 `thread::Builder::new().stack_size(64MB)` 里跑。应用运行时（release + tokio 线程 2MB）未观察到问题，但如遇大文件崩溃优先怀疑此处。

### 2026-11-29 serde untagged 枚举里保留关键字冲突

- 现象：`let final = ...` 编译报错（Rust 保留字）。
- 解决：变量命名避开 `final`、`gen` 等保留字。

### 2026-11-29 Tauri v2 拖放打开文件：webview 的 File 对象没有 path

- 现象：HTML5 drop 事件里 `file.path` 为 undefined，且 @tauri-apps/api 2.12.5 无 `getPathForFile` 导出。
- 解决：用 `getCurrentWebview().onDragDropEvent()` 原生事件，payload drop 分支自带 `paths`。

### 2026-11-29 el-tree-v2 懒加载刷新会丢失展开/数据

- 现象：编辑后需要整树重载，直接换 `:key` 会丢展开状态。
- 解决：自维护 `expandedKeys` 集合，刷新后通过 `default-expanded-keys` 恢复（懒加载节点重新触发 load）。

### 2026-11-29 空 path 未解析为文档根

- 现象：`move_tag(src=[Name("b")], dest_parent=[])`（目标是根 compound）报 "Entry not found"。
- 原因：`resolve_ref_impl` 对空 path 直接 `split_first()?` 返回 None，而可变版 `resolve_mut` 对空 path 已返回根；两版行为不一致。
- 解决：`resolve_ref_impl` 空 path 时对 NBT 文档返回根。教训：同一寻址逻辑的读写两版必须同步处理边界路径。

### 2026-11-29 el-tree-v2 node-drop 的兄弟索引查找

- 现象：before/after 拖放需要知道 dropNode 在父中的索引，但 NodeDto 里没有 key。
- 解决：用 `pathKey(node.path)` 与 `getChildren` 返回的兄弟逐一比对求 index；before 用该 index，after +1。inside 直接放末尾（child_count），后端 move_tag 会 `min(len)` 截断。

## 2026-11-29 GUI 交互测试（computer-use 实测真实 MC 存档）发现并修复的 bug

### List-of-Compound 读取被拒绝（严重，已修复）

- 现象：folder 打开真实 MC level.dat 后展开报 "Unsupported tag type found in a list: Compound"。
- 原因：fnbt read_list_payload 用 has_value() 校验元素类型，把 Compound/List（容器）也拒了；C# 只拒绝 End/Unknown。
- 解决：移除 has_value 检查，仅允许任意合法 tag 类型；补 2 个回归测试（List of Compound、List of List of Compound）。教训：47 个移植测试的样例只有 List of String，真实数据覆盖靠 GUI 实测补上。

### el-tree-v2 不支持 lazy/load（架构性，已修复）

- 现象：树永远显示 "No Data" 且无错误。
- 原因：el-tree-v2（VirtualizedTree）源码与类型定义中根本没有 lazy/load 实现，:load prop 被静默忽略。
- 解决：换回 el-tree（非虚拟）+ lazy。教训：选型时必须查组件源码确认 API 存在，不能只看文档模糊记忆。

### folder 内子文档根节点展开无限递归（已修复）

- 现象：folder 树中展开 level.dat 的根 Compound 出现无穷 "Compound 2" 链。
- 原因：子文档根节点的展开请求路径（[File 段]）与 File 导航节点的请求路径相同，folder 分支对两者都返回根 dto 本身。
- 解决：前端路由规则三分——Folder/File 导航节点用树根文档+tree_path；子文档根（path 空、tree_path 有前缀）用子文档 id+空 path；其余用 doc_id+path。

### 切换文档/刷新后树偶发空白（时序竞态，已缓解）

- 现象：treeKey 重建后 lazy root load 偶发不触发，显示 No Data；再点一次刷新恢复。
- 解决：去掉重建后恢复 expandedKeys 的二次赋值（对新建懒树有扰动）；简化为同步 treeKey++。实测打开 9 行 → 刷新 18 行稳定。若再遇空白点一次刷新即可。

### Windows 原生"选择文件夹"对话框 CUA 不可操作

- 现象：computer-use 无法观察/输入 #32770 文件夹选择对话框（capture invalid_target；type/paste/Enter 均无效果）。
- 解决：测试时直接写 %APPDATA%/com.nbtstudio.app/recent.json 再走 UI 最近文件菜单打开（等价路径）。文件选择对话框（非文件夹模式）的 AX 树可见，可用 setValue+打开按钮操作。

### 2026-11-29 UI 对齐原版（响应"界面差别太大"反馈）

- 现象：树的呈现与原版 NBT Studio 差异大（类型文字徽章、"Compound 18"无括号格式、无根节点行、无菜单栏）。
- 解决：
  1. NodeDto 增加 list_element_type（List 元素类型小写名），前端 label 格式对齐原版：`名称: 值`（标量）、`名称: [N entries]`（compound）、`名称: [N int]`（list，单复数区分 entry/entries）。
  2. 图标改为原版式字母方块（B/S/I/L/f/d/{}/[]，各自配色），去掉类型文字徽章。
  3. 根节点行为对齐：未命名根用文件名作标签（`level.dat: [2 entries]`），level 0 显示根节点（原版结构）。
  4. 加原版式菜单栏 File/Edit/Search/Help（el-menu）+ 缩进参考线 CSS。
- 附加坑：folder e2e 断言依赖旧根名行为（Some("")），行为变更后需同步更新测试（Some("level.dat")）。

### 2026-11-29 布局重构中间态交接（代码当前不可编译）

- 现象：App.vue 已重写为树占满+右键菜单结构，但配套改动未完成即交接。
- 缺口（恢复时按 current-task.md「当前问题」清单补齐）：NbtTree 缺 node-contextmenu emit 与 docId=0 静默处理；style.css 密度/ctx-menu 重写被中断未写入；i18n 缺 recent.title；App.vue 有未使用变量 namedSelection。
- 教训：大模板全量重写应一次连同配套（事件 emit、样式、i18n）完成后再构建验证，分多轮补丁容易留下中间态。
