use std::env;
use std::fs;
use std::io::Read;
use std::path::PathBuf;

use docx_rs::*;

fn main() {
    let args: Vec<String> = env::args().collect();

    let mut title: Option<String> = None;
    let mut page: Option<usize> = None;
    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--title" => {
                i += 1;
                if i >= args.len() {
                    eprintln!("错误: --title 需要一个值");
                    std::process::exit(1);
                }
                title = Some(args[i].clone());
            }
            "--page" => {
                i += 1;
                if i >= args.len() {
                    eprintln!("错误: --page 需要一个数值");
                    std::process::exit(1);
                }
                page = Some(args[i].parse().expect("--page 必须是数字"));
            }
            "--help" | "-h" => {
                println!("用法: docx_gen [OPTIONS]");
                println!();
                println!("批量修改当前目录下所有 .docx 文件的正文格式：");
                println!("  - 中文字体: 宋体 (小四, 12pt)");
                println!("  - 英文字体: Times New Roman");
                println!("  - 首行缩进: 2字符 (w:firstLineChars=\"200\")");
                println!();
                println!("选项:");
                println!("  --title <文本>  从包含此文本的段落之后开始处理");
                println!("  --page <N>      从第 N 页之后开始处理");
                println!("  -h, --help      显示帮助");
                std::process::exit(0);
            }
            other => {
                eprintln!("未知参数: {}", other);
                eprintln!("使用 --help 查看帮助");
                std::process::exit(1);
            }
        }
        i += 1;
    }

    let entries = fs::read_dir(".").expect("无法读取当前目录");
    let mut files: Vec<PathBuf> = Vec::new();
    for entry in entries {
        let entry = entry.expect("无法读取目录项");
        let path = entry.path();
        if path.extension().map_or(false, |ext| ext == "docx") {
            files.push(path);
        }
    }

    if files.is_empty() {
        eprintln!("当前目录下没有找到 .docx 文件");
        std::process::exit(1);
    }

    println!("找到 {} 个 .docx 文件", files.len());
    for file in &files {
        println!("处理: {}", file.display());
        process_file(file, title.as_deref(), page);
    }
    println!("全部完成!");
}

fn process_file(path: &PathBuf, title: Option<&str>, page: Option<usize>) {
    let mut file = fs::File::open(path).unwrap_or_else(|e| {
        eprintln!("  无法打开 {}: {}", path.display(), e);
        std::process::exit(1);
    });
    let mut buf = Vec::new();
    file.read_to_end(&mut buf).expect("读取文件失败");

    let mut docx = read_docx(&buf).unwrap_or_else(|e| {
        eprintln!("  无法解析 {}: {:?}", path.display(), e);
        std::process::exit(1);
    });

    let start_idx = find_start_index(&docx, title, page);
    if start_idx > 0 {
        println!("  从第 {} 个元素开始处理", start_idx);
    }

    let mut count = 0u32;
    for idx in start_idx..docx.document.children.len() {
        if let DocumentChild::Paragraph(ref mut p) = docx.document.children[idx] {
            if is_heading(p) {
                continue;
            }
            apply_font_and_size(p);
            apply_first_line_indent(p);
            count += 1;
        }
    }

    println!("  修改了 {} 个段落", count);

    let xml_docx = docx.build();
    let mut out = fs::File::create(path).unwrap_or_else(|e| {
        eprintln!("  无法写入 {}: {}", path.display(), e);
        std::process::exit(1);
    });
    xml_docx.pack(&mut out).expect("打包 docx 失败");
}

// ── 定位起始位置 ──────────────────────────────────────────────

fn find_start_index(docx: &Docx, title: Option<&str>, page: Option<usize>) -> usize {
    if let Some(t) = title {
        for (i, child) in docx.document.children.iter().enumerate() {
            if let DocumentChild::Paragraph(p) = child {
                if paragraph_text(p).contains(t) {
                    println!("  在第 {} 个元素找到标题 \"{}\"", i, t);
                    return i + 1;
                }
            }
        }
        eprintln!("  警告: 未找到包含 \"{}\" 的段落，将处理全部内容", t);
        return 0;
    }

    if let Some(target) = page {
        let mut cur_page: usize = 1;
        for (i, child) in docx.document.children.iter().enumerate() {
            if let DocumentChild::Paragraph(p) = child {
                if p.property.page_break_before == Some(true) {
                    cur_page += 1;
                    if cur_page > target {
                        return i;
                    }
                }
                for pc in &p.children {
                    if let ParagraphChild::Run(run) = pc {
                        for rc in &run.children {
                            if matches!(rc, RunChild::Break(b) if *b == Break::new(BreakType::Page))
                            {
                                cur_page += 1;
                                if cur_page > target {
                                    return i + 1;
                                }
                            }
                        }
                    }
                }
            }
        }
        eprintln!("  警告: 文档不足 {} 页，将处理全部内容", target);
        return 0;
    }

    0
}

// ── 段落文本提取 ──────────────────────────────────────────────

fn paragraph_text(p: &Paragraph) -> String {
    let mut s = String::new();
    for child in &p.children {
        collect_run_text(child, &mut s);
    }
    s
}

fn collect_run_text(child: &ParagraphChild, out: &mut String) {
    match child {
        ParagraphChild::Run(run) => {
            for rc in &run.children {
                if let RunChild::Text(t) = rc {
                    out.push_str(&t.text);
                }
            }
        }
        ParagraphChild::Hyperlink(hl) => {
            for hc in &hl.children {
                collect_run_text(hc, out);
            }
        }
        _ => {}
    }
}

// ── 标题判断 ─────────────────────────────────────────────────

fn is_heading(p: &Paragraph) -> bool {
    if p.property.outline_lvl.is_some() {
        return true;
    }
    if let Some(ref style) = p.property.style {
        let v = style.val.to_lowercase();
        if v.contains("heading")
            || v.contains("title")
            || v.contains("toc")
            || v.contains("caption")
        {
            return true;
        }
    }
    false
}

// ── 格式修改 ─────────────────────────────────────────────────

/// 中文宋体小四 (12pt = 24 半磅)，英文 Times New Roman
fn apply_font_and_size(p: &mut Paragraph) {
    for child in &mut p.children {
        match child {
            ParagraphChild::Run(run) => {
                set_run_format(run);
            }
            ParagraphChild::Hyperlink(hl) => {
                for hc in &mut hl.children {
                    if let ParagraphChild::Run(run) = hc {
                        set_run_format(run);
                    }
                }
            }
            _ => {}
        }
    }
}

fn set_run_format(run: &mut Run) {
    run.run_property = std::mem::take(&mut run.run_property)
        .fonts(
            RunFonts::new()
                .east_asia("宋体")
                .ascii("Times New Roman")
                .hi_ansi("Times New Roman")
                .cs("Times New Roman"),
        )
        .size(24);
}

/// 首行缩进 2 字符 (w:firstLineChars="200")
fn apply_first_line_indent(p: &mut Paragraph) {
    if let Some(ref mut indent) = p.property.indent {
        indent.special_indent = Some(SpecialIndentType::FirstLine(0));
        indent.first_line_chars = Some(200);
        indent.hanging_chars = None;
    } else {
        p.property.indent = Some(first_line_chars_indent());
    }
}

fn first_line_chars_indent() -> Indent {
    Indent::new(None, Some(SpecialIndentType::FirstLine(0)), None, None).first_line_chars(200)
}
