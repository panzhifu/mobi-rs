use crate::record::RawRecords;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TocEntry {
    pub title: String,
    pub src: Option<String>,
    pub filepos: Option<u32>,
    pub level: u32,
    pub children: Vec<TocEntry>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TocSource {
    Ncx,
    CtocHtml,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Toc {
    pub source: TocSource,
    pub entries: Vec<TocEntry>,
}
// 从记录中提取目录
pub(crate) fn extract_toc(records: &RawRecords, index_range: Option<std::ops::Range<usize>>) -> Option<Toc> {
    if let Some(toc) = extract_ncx(records, index_range.as_ref()) {
        return Some(toc);
    }
    extract_ctoc(records, index_range.as_ref())
}

// 从记录中提取 NCX 目录
fn extract_ncx(records: &RawRecords, index_range: Option<&std::ops::Range<usize>>) -> Option<Toc> {
    let slice = match index_range {
        Some(range) => records.range(range.clone()),
        None => records.records(),
    };

    for record in slice {
        if record.content.windows(5).any(|w| w == b"<ncx" || w == b"<NCX")
            || record.content.windows(7).any(|w| w == b"<navMap")
        {
            let xml = String::from_utf8_lossy(record.content);
            let entries = parse_ncx(&xml);
            if !entries.is_empty() {
                return Some(Toc {
                    source: TocSource::Ncx,
                    entries,
                });
            }
        }
    }
    None
}

// 从记录中提取ctoc
fn extract_ctoc(records: &RawRecords, index_range: Option<&std::ops::Range<usize>>) -> Option<Toc> {
    let slice = match index_range {
        Some(range) => records.range(range.clone()),
        None => records.records(),
    };

    for record in slice {
        if record.content.len() >= 4 && &record.content[..4] == b"CTOC" {
            let html = String::from_utf8_lossy(&record.content[4..]);
            let entries = parse_ctoc_html(&html);
            if !entries.is_empty() {
                return Some(Toc {
                    source: TocSource::CtocHtml,
                    entries,
                });
            }
        }
    }
    None
}

// 解析 NCX XML，生成目录条目列表
fn parse_ncx(xml: &str) -> Vec<TocEntry> {
    let mut entries: Vec<TocEntry> = Vec::new();
    let mut stack: Vec<TocEntry> = Vec::new();
    let mut i = 0usize;

    while let Some(open) = xml[i..].find('<') {
        let start = i + open;
        let end = match xml[start..].find('>') {
            Some(end) => start + end,
            None => break,
        };
        let tag = xml[start + 1..end].trim();

        if tag.starts_with("navPoint") {
            stack.push(TocEntry {
                title: String::new(),
                src: None,
                filepos: None,
                level: stack.len() as u32,
                children: Vec::new(),
            });
        } else if tag.starts_with("/navPoint") {
            if let Some(mut entry) = stack.pop() {
                if entry.title.is_empty() {
                    entry.title = String::from("(untitled)");
                }
                if let Some(parent) = stack.last_mut() {
                    parent.children.push(entry);
                } else {
                    entries.push(entry);
                }
            }
        } else if tag.starts_with("text") {
            if let Some(close) = xml[end + 1..].find("</text>") {
                if let Some(last) = stack.last_mut() {
                    if last.title.is_empty() {
                        let text = xml[end + 1..end + 1 + close].trim();
                        last.title = decode_entities(text);
                    }
                }
                i = end + 1 + close + "</text>".len();
                continue;
            }
        } else if tag.starts_with("content") {
            if let Some(src) = extract_attr(tag, "src") {
                if let Some(last) = stack.last_mut() {
                    if last.src.is_none() {
                        last.src = Some(src.clone());
                    }
                    if last.filepos.is_none() {
                        if let Some(filepos) = extract_filepos(&src) {
                            last.filepos = Some(filepos);
                        }
                    }
                }
            }
        }

        i = end + 1;
    }

    entries
}
// 解析 CTOC HTML，生成目录条目列表
fn parse_ctoc_html(html: &str) -> Vec<TocEntry> {
    let mut entries: Vec<TocEntry> = Vec::new();
    let mut parents: Vec<usize> = Vec::new();
    let mut i = 0usize;

    while let Some(open) = html[i..].find('<') {
        let start = i + open;
        let end = match html[start..].find('>') {
            Some(end) => start + end,
            None => break,
        };
        let tag = html[start + 1..end].trim();

        if tag.starts_with("li") || tag.starts_with("LI") {
            // no-op
        } else if tag.starts_with("/li") || tag.starts_with("/LI") {
            // no-op
        } else if tag.starts_with("a") || tag.starts_with("A") {
            if let Some(close) = html[end + 1..].find("</a>") {
                let text_raw = html[end + 1..end + 1 + close].trim();
                let text = decode_entities(text_raw);
                let filepos = extract_attr_ascii(tag, "filepos")
                    .and_then(|value| value.parse::<u32>().ok());
                let src = extract_attr_ascii(tag, "href");

                let entry = TocEntry {
                    title: if text.is_empty() { String::from("(untitled)") } else { text },
                    src,
                    filepos,
                    level: parents.len() as u32,
                    children: Vec::new(),
                };

                if let Some(parent_idx) = parents.last().copied() {
                    append_child(&mut entries, parent_idx, entry);
                } else {
                    entries.push(entry);
                }

                i = end + 1 + close + "</a>".len();
                continue;
            }
        } else if tag.starts_with("ul") || tag.starts_with("UL") {
            if let Some(last_idx) = last_entry_index(&mut entries) {
                parents.push(last_idx);
            }
        } else if tag.starts_with("/ul") || tag.starts_with("/UL") {
            parents.pop();
        }

        i = end + 1;
    }

    entries
}

// 从标签字符串中提取指定属性值
fn extract_attr(tag: &str, name: &str) -> Option<String> {
    let pattern = format!("{}=", name);
    let start = tag.find(&pattern)? + pattern.len();
    let bytes = tag.as_bytes();
    let quote = bytes.get(start).copied()?;
    if quote != b'"' && quote != b'\'' {
        return None;
    }
    let quote_char = quote as char;
    let rest = &tag[start + 1..];
    let end = rest.find(quote_char)?;
    Some(rest[..end].to_string())
}

// 从标签字符串中提取指定属性值
fn extract_attr_ascii(tag: &str, name: &str) -> Option<String> {
    let mut i = 0;
    while i + name.len() + 1 < tag.len() {
        let slice = &tag[i..];
        if slice.len() < name.len() + 1 {
            return None;
        }
        if slice[..name.len()].eq_ignore_ascii_case(name)
            && slice.as_bytes().get(name.len()) == Some(&b'=')
        {
            let start = i + name.len() + 1;
            let bytes = tag.as_bytes();
            let quote = bytes.get(start).copied()?;
            if quote != b'"' && quote != b'\'' {
                return None;
            }
            let quote_char = quote as char;
            let rest = &tag[start + 1..];
            let end = rest.find(quote_char)?;
            return Some(rest[..end].to_string());
        }
        i += 1;
    }
    None
}
// 从链接中提取 filepos 数值
fn extract_filepos(src: &str) -> Option<u32> {
    let marker = "filepos=";
    let idx = src.find(marker)? + marker.len();
    let digits: String = src[idx..]
        .chars()
        .take_while(|c| c.is_ascii_digit())
        .collect();
    if digits.is_empty() {
        None
    } else {
        digits.parse::<u32>().ok()
    }
}
// 解码常见 HTML 实体
fn decode_entities(input: &str) -> String {
    if !input.contains('&') {
        return input.to_string();
    }
    input
        .replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
}

// 获取最后一个条目索引
fn last_entry_index(entries: &mut [TocEntry]) -> Option<usize> {
    let mut idx = entries.len().checked_sub(1)?;
    loop {
        if entries[idx].children.is_empty() {
            return Some(idx);
        }
        let child_len = entries[idx].children.len();
        idx = child_len.checked_sub(1)?;
    }
}

// 添加子条目
fn append_child(entries: &mut Vec<TocEntry>, parent_idx: usize, child: TocEntry) {
    fn push_at(node: &mut TocEntry, depth: u32, child: TocEntry) {
        if depth == 0 {
            node.children.push(child);
            return;
        }
        if let Some(last) = node.children.last_mut() {
            push_at(last, depth - 1, child);
        } else {
            node.children.push(child);
        }
    }

    if let Some(parent) = entries.get_mut(parent_idx) {
        let depth = child.level.saturating_sub(1);
        push_at(parent, depth, child);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_simple_ncx() {
        let xml = r#"
        <ncx>
            <navMap>
                <navPoint id="1">
                    <navLabel><text>Chapter 1</text></navLabel>
                    <content src="book.html#filepos=100" />
                </navPoint>
                <navPoint id="2">
                    <navLabel><text>Chapter 2</text></navLabel>
                    <content src="book.html#filepos=200" />
                </navPoint>
            </navMap>
        </ncx>
        "#;

        let entries = parse_ncx(xml);
        assert_eq!(entries.len(), 2);
        assert_eq!(entries[0].title, "Chapter 1");
        assert_eq!(entries[0].filepos, Some(100));
        assert_eq!(entries[1].title, "Chapter 2");
        assert_eq!(entries[1].filepos, Some(200));
    }

    #[test]
    fn parse_ctoc_html_basic() {
        let html = r#"
        <ul>
            <li><a filepos="120">Intro</a></li>
            <li><a filepos="240">Chapter 1</a></li>
        </ul>
        "#;

        let entries = parse_ctoc_html(html);
        assert_eq!(entries.len(), 2);
        assert_eq!(entries[0].title, "Intro");
        assert_eq!(entries[0].filepos, Some(120));
        assert_eq!(entries[1].title, "Chapter 1");
        assert_eq!(entries[1].filepos, Some(240));
    }
}
