# docx_gen

批量修改 `.docx` 文件正文格式的命令行工具，基于 [docx-rs](https://github.com/reigadegr/docx-rs)。

## 功能

对当前目录下所有 `.docx` 文件的**正文段落**执行以下格式修改：

| 项目 | 修改内容 |
|------|----------|
| 中文字体 | 宋体 (`w:eastAsia`) |
| 英文字体 | Times New Roman (`w:ascii` / `w:hAnsi` / `w:cs`) |
| 字号 | 小四 (12pt，XML 中为 `w:val="24"` 半磅) |
| 首行缩进 | 2 字符 (`w:firstLineChars="200"`) |

### 自动跳过的内容

以下段落**不会被修改**：

- 标题样式段落（Heading 1–9、Title、Subtitle、TOC、Caption 等）
- 带大纲级别（`outlineLvl`）的段落
- 起始位置之前的段落（取决于 `--title` 或 `--page` 参数）

### 起始位置定位

支持两种方式指定从哪里开始修改：

- **`--title`**：找到包含指定文本的段落，从该段落**之后**开始处理
- **`--page`**：计算文档中的显式分页符，从指定页码**之后**开始处理

如果都不指定，则处理文档中的全部正文段落。

## 用法

```bash
# 构建
cargo build --release

# 查看帮助
cargo run --release --bin docx_gen -- --help

# 处理当前目录下所有 .docx（全文）
cargo run --release --bin docx_gen

# 从"绪论"标题之后开始处理
cargo run --release --bin docx_gen -- --title "绪论"

# 从第 5 页之后开始处理
cargo run --release --bin docx_gen -- --page 5
```

### 参数说明

| 参数 | 说明 |
|------|------|
| `--title <文本>` | 从包含此文本的段落之后开始处理。匹配到的标题段落本身不会被修改 |
| `--page <N>` | 从第 N 页之后开始处理。页码通过计算显式分页符（`<w:br w:type="page"/>` 和 `pageBreakBefore`）确定 |
| `-h, --help` | 显示帮助信息 |

### 使用示例

```bash
# 把论文目录下的所有 docx 格式化
cd ~/thesis/
docx_gen --title "绪论"

# 只修改第 3 页之后的内容
docx_gen --page 3
```

## 处理逻辑

```
读取 .docx
  │
  ├─ 定位起始位置（--title / --page / 全文）
  │
  └─ 遍历文档元素
       │
       ├─ 跳过：标题样式 / 大纲级别段落
       ├─ 跳过：起始位置之前的段落
       │
       └─ 修改正文段落：
            ├─ 字体 → 宋体 + Times New Roman
            ├─ 字号 → 24 (小四)
            └─ 缩进 → firstLineChars=200 (首行2字符)
```

## 依赖

```toml
[dependencies]
docx-rs = { git = "https://github.com/reigadegr/docx-rs", branch = "main" }
```

## 构建环境

- Rust (edition 2024)
- 无其他外部依赖

## 注意事项

- 工具会**直接覆盖**原文件，建议提前备份
- 页码模式（`--page`）依赖文档中的显式分页符，自动分页无法被检测到
- 如果指定的标题文本不存在，会打印警告并处理全部内容
- 超链接内部的文本格式也会被修改
