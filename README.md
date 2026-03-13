# mobi-rs
[![Build Status](https://github.com/vv9k/mobi-rs/workflows/mobi-rs%20CI/badge.svg)](https://github.com/vv9k/mobi-rs/actions?query=workflow%3A%22mobi-rs+CI%22)
[![crates.io](https://img.shields.io/crates/v/mobi)](https://crates.io/crates/mobi)
[![crates.io](https://img.shields.io/crates/l/mobi)](https://github.com/vv9k/mobi-rs/blob/master/LICENSE)
[![Docs](https://img.shields.io/badge/docs-master-brightgreen)](https://docs.rs/mobi)  
A crate to work with MOBI format ebooks.
>This project is a modified version of [https://github.com/vv9k/mobi-rs], originally licensed under the MIT License.（本项目是 [原项目地址] 的修改版本，原项目基于 MIT 许可证开源。）

## 改动说明
- 增加封面获取接口
- 增加目录（TOC）获取接口
  - 支持 KF8 NCX
  - 支持 MOBI6 CTOC

## 安装

### 使用本仓库
在 `Cargo.toml` 中添加：

```toml
[dependencies]
mobi = { git = "https://github.com/panzhifu/mobi-rs" }
```

### 使用 crates.io

```toml
[dependencies]
mobi = "0.8"
```

## 基础示例

```rust
use mobi::{Mobi, MobiError};

fn main() -> Result<(), MobiError> {
    let book = vec![0, 0, 0];
    // You can either create a Mobi struct from a slice
    let m = Mobi::new(&book)?;
    // Or from an instance of io::Read
    let stdin = std::io::stdin();
    let mut handle = stdin.lock();
    let m = Mobi::from_read(&mut handle)?;
    // Or from filesystem
    let m = Mobi::from_path("/some/path/to/book.mobi")?;

    // Access metadata
    let title = m.title();
    let author = m.author().unwrap_or_default();
    let publisher = m.publisher().unwrap_or_default();
    let desc = m.description().unwrap_or_default();
    let isbn = m.isbn().unwrap_or_default();
    let pub_date = m.publish_date().unwrap_or_default();
    let contributor = m.contributor().unwrap_or_default();

    // Access Headers
    let metadata = &m.metadata;
    let header = &metadata.header; // Normal Header
    let pdheader = &metadata.palmdoc; // PalmDOC Header
    let mheader = &metadata.mobi; // MOBI Header
    let exth = &metadata.exth; // Extra Header

    // Access content
    let content = m.content_as_string();

    // Cover
    let cover = m.cover_image_as_bytes();

    Ok(())
}
```

## 目录（TOC）示例

```rust
use mobi::{Mobi, MobiError};

fn main() -> Result<(), MobiError> {
    let m = Mobi::from_path("/some/path/to/book.mobi")?;

    if let Some(toc) = m.toc() {
        println!("TOC source: {:?}", toc.source);
        for entry in toc.entries {
            println!("- {} ({:?})", entry.title, entry.filepos);
        }
    }

    Ok(())
}
```

## Usage
- add to `Cargo.toml`
```toml
[dependencies]
mobi = "0.8"
```
- `main.rs`
```rust
use mobi::{Mobi, MobiError};
fn main() -> Result<(), MobiError> {
    let book = vec![0, 0, 0];
    // You can either create a Mobi struct from a slice
    let m = Mobi::new(&book)?;
    // Or from an instance of io::Read
    let stdin = std::io::stdin();
    let mut handle = stdin.lock();
    let m = Mobi::from_read(&mut handle)?;
    // Or from filesystem
    let m = Mobi::from_path("/some/path/to/book.mobi")?;

    // Access metadata
    let title = m.title();
    let author = m.author().unwrap_or_default();
    let publisher = m.publisher().unwrap_or_default();
    let desc = m.description().unwrap_or_default();
    let isbn = m.isbn().unwrap_or_default();
    let pub_date = m.publish_date().unwrap_or_default();
    let contributor = m.contributor().unwrap_or_default();

    // Access Headers
    let metadata = &m.metadata;
    let header = &metadata.header; // Normal Header
    let pdheader = &metadata.palmdoc; // PalmDOC Header
    let mheader = &metadata.mobi; // MOBI Header
    let exth = &metadata.exth; // Extra Header

    // Access content
    let content = m.content_as_string();

    Ok(())
}
```
## License
[**The MIT License (MIT)**](https://github.com/vv9k/mobi-rs/blob/master/LICENSE)
## Thanks to
[kroo](https://github.com/kroo/mobi-python) for inspiration and idea.
