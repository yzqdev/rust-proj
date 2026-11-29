# textkit

`textkit` 是 klee workspace 中的正式文本处理 CLI，提供五个命令：

- `reverse`：按 Unicode grapheme cluster 反转文本
- `count`：统计字符、单词、行数
- `slug`：生成小写 ASCII slug
- `bytes`：统计 UTF-8 字节频率
- `md5-file`：计算文件 MD5，大文件使用 mmap 分块哈希

核心逻辑位于 `src/lib.rs`，CLI 位于 `src/main.rs`。

## 用法

从 workspace 根构建：

```powershell
cd F:\rust-proj\rust-study\klee
cargo build -p textkit --release
$cli = "F:\deps\cargo-target\release\textkit.exe"
```

示例：

```powershell
& $cli reverse "Hello"
Get-Content input.txt -Raw | & $cli count
& $cli count --json "one two"
& $cli slug "  Hello, Rust 世界!  "
& $cli bytes "aa"
& $cli md5-file large.bin
& $cli md5-file large.bin --stats
& $cli md5-file large.bin --json
& $cli reverse --input input.txt --output reversed.txt
& $cli --help
& $cli --version
```

注意：`Hello` 反转结果为 `olleH`（保留大小写）。

全局参数：

- `-i, --input FILE`：从文件读取；默认 stdin
- `-o, --output FILE`：写入文件；默认 stdout
- `--force`：覆盖已有输出文件
- `--json`：`count`、`bytes`、`md5-file` 使用 JSON 输出
- `--stats`：`md5-file` 输出大小、耗时和吞吐到 stderr

md5-file 性能策略：

- `< 32 MiB`：1 MiB 缓冲流式读取
- `>= 32 MiB`：mmap 后按 1 MiB 分块哈希，减少用户态/内核态复制，适合 4 GiB 以上文件
- stdout 只输出 MD5；默认固定在 stderr 输出一行耗时（含处理模式和吞吐），`--stats` 输出完整统计，不污染管道

错误写入 stderr，转换结果写入 stdout 或目标文件。
