//! Formal validation of the HTML → Markdown contract.
//!
//! `tests/property.rs` (v25) guards the *helpers* (truncation, diff, redaction).
//! This suite guards the *conversion pipeline* — the surface every consumer
//! (CLI, MCP, library) depends on.
//!
//! Every property below is a universally quantified statement:
//!
//! ```text
//! ∀ d ∈ Documents.  P(d)
//! ```
//!
//! Three kinds of statement are used, in decreasing strength:
//!
//! 1. **Independent oracle** (`convert_matches_independent_oracle`) — a
//!    ~40-line reference model of the conversion contract lives *in this test
//!    file* and states the expected Markdown for a restricted HTML subset.
//!    The implementation is compared against it line-for-line. This is the
//!    strongest check: it is not a restatement of the implementation.
//! 2. **Semantic invariants** — content fidelity, noise containment, heading
//!    order, option contracts, structural validity. These hold for every
//!    generated document.
//! 3. **Algebraic laws** — determinism, idempotence of the plain-text
//!    projection and of link absolutization.
//!
//! The generator keeps every text Markdown-free (letters, digits, single
//! spaces) so that Markdown escaping cannot rewrite the oracle's expectation,
//! and suffixes every block with its index so the block-deduplication pass
//! (which drops repeated blocks over 20 characters) cannot silently drop
//! content.

use proptest::prelude::*;
use web2md::{ConvertOptions, PageMetadata, PageToMarkdown};

const BASE: &str = "https://example.com/dir/page";

// ---------------------------------------------------------------------------
// Document model
// ---------------------------------------------------------------------------

/// Heading level. A closed set keeps the oracle's match exhaustive.
#[derive(Clone, Copy, Debug)]
enum Level {
    H1,
    H2,
    H3,
    H4,
    H5,
    H6,
}

impl Level {
    fn number(self) -> u8 {
        match self {
            Level::H1 => 1,
            Level::H2 => 2,
            Level::H3 => 3,
            Level::H4 => 4,
            Level::H5 => 5,
            Level::H6 => 6,
        }
    }
}

/// One content block of a generated document.
#[derive(Clone, Debug)]
enum Block {
    /// Heading.
    H(Level, String),
    Para(String),
    /// Anchor: (label, href).
    Link(String, String),
    Ul(Vec<String>),
    Ol(Vec<String>),
    Quote(String),
    Strong(String),
    Em(String),
    /// Emphasis glued to surrounding words: `<p>before<em>mid</em>after</p>`.
    /// The whitespace between the words and the markers is collapsed away by
    /// the converter, so the markers must re-introduce a word boundary —
    /// otherwise the emphasis is intraword and never rendered.
    Inline(String, String, String),
    Code(String),
    Pre(String),
    Table(Vec<Vec<String>>),
    /// Image: (src, alt).
    Img(String, String),
    Hr,
    /// Boilerplate that must never reach the output: (tag, marker).
    Noise(&'static str, String),
}

/// Every noise tag the pipeline is contracted to remove.
const NOISE_TAGS: &[&str] = &[
    "script", "style", "nav", "footer", "aside", "noscript", "form", "header", "comment",
];

impl Block {
    /// Text a reader of the Markdown output must still be able to see.
    fn content_texts(&self) -> Vec<&str> {
        match self {
            Block::H(_, t) => vec![t],
            Block::Para(t) => vec![t],
            Block::Link(t, _) => vec![t],
            Block::Ul(items) | Block::Ol(items) => items.iter().map(String::as_str).collect(),
            Block::Quote(t) => vec![t],
            Block::Strong(t) => vec![t],
            Block::Em(t) => vec![t],
            Block::Inline(before, mid, after) => vec![before, mid, after],
            Block::Code(t) => vec![t],
            Block::Pre(t) => vec![t],
            Block::Table(rows) => rows.iter().flatten().map(String::as_str).collect(),
            Block::Img(_, alt) => vec![alt],
            Block::Hr | Block::Noise(_, _) => vec![],
        }
    }
}

/// Render a document to HTML.
fn render_html(blocks: &[Block]) -> String {
    let mut html = String::new();
    for block in blocks {
        match block {
            Block::H(level, text) => {
                let level = level.number();
                html.push_str(&format!("<h{level}>{text}</h{level}>"));
            }
            Block::Para(text) => html.push_str(&format!("<p>{text}</p>")),
            Block::Link(text, href) => {
                html.push_str(&format!("<p><a href=\"{href}\">{text}</a></p>"));
            }
            Block::Ul(items) => {
                html.push_str("<ul>");
                for item in items {
                    html.push_str(&format!("<li>{item}</li>"));
                }
                html.push_str("</ul>");
            }
            Block::Ol(items) => {
                html.push_str("<ol>");
                for item in items {
                    html.push_str(&format!("<li>{item}</li>"));
                }
                html.push_str("</ol>");
            }
            Block::Quote(text) => html.push_str(&format!("<blockquote>{text}</blockquote>")),
            Block::Strong(text) => html.push_str(&format!("<p><strong>{text}</strong></p>")),
            Block::Em(text) => html.push_str(&format!("<p><em>{text}</em></p>")),
            Block::Inline(before, mid, after) => html.push_str(&format!(
                "<p>{before}<em>{mid}</em>{after}</p>"
            )),
            Block::Code(text) => html.push_str(&format!("<p><code>{text}</code></p>")),
            Block::Pre(text) => html.push_str(&format!("<pre><code>{text}</code></pre>")),
            Block::Table(rows) => {
                html.push_str("<table>");
                for row in rows {
                    html.push_str("<tr>");
                    for cell in row {
                        html.push_str(&format!("<td>{cell}</td>"));
                    }
                    html.push_str("</tr>");
                }
                html.push_str("</table>");
            }
            Block::Img(src, alt) => html.push_str(&format!("<img src=\"{src}\" alt=\"{alt}\">")),
            Block::Hr => html.push_str("<hr>"),
            Block::Noise(tag, marker) => match *tag {
                "comment" => html.push_str(&format!("<!-- {marker} -->")),
                "script" => html.push_str(&format!("<script>var marker = \"{marker}\";</script>")),
                "style" => html.push_str(&format!("<style>.c{{content:\"{marker}\"}}</style>")),
                other => html.push_str(&format!("<{other}>{marker}</{other}>")),
            },
        }
    }
    html
}

/// The independent oracle: the Markdown lines a conforming converter must
/// emit for `blocks`. Written from the conversion contract, not from the
/// implementation.
fn model_lines(blocks: &[Block]) -> Vec<String> {
    let mut out = Vec::new();
    for block in blocks {
        match block {
            // H1/H2 are setext headings, H3+ are ATX.
            Block::H(Level::H1, text) => {
                out.push(text.clone());
                out.push("==========".to_string());
            }
            Block::H(Level::H2, text) => {
                out.push(text.clone());
                out.push("----------".to_string());
            }
            Block::H(Level::H3, text) => out.push(format!("### {text} ###")),
            Block::H(Level::H4, text) => out.push(format!("#### {text} ####")),
            Block::H(Level::H5, text) => out.push(format!("##### {text} #####")),
            Block::H(Level::H6, text) => out.push(format!("###### {text} ######")),
            Block::Para(text) => out.push(text.clone()),
            Block::Link(text, href) => out.push(format!("[{text}]({href})")),
            Block::Ul(items) => out.extend(items.iter().map(|i| format!("* {i}"))),
            Block::Ol(items) => {
                out.extend(items.iter().enumerate().map(|(i, s)| format!("{}. {s}", i + 1)))
            }
            Block::Quote(text) => out.push(format!("> {text}")),
            Block::Strong(text) => out.push(format!("**{text}**")),
            Block::Em(text) => out.push(format!("*{text}*")),
            // The word boundary the converter re-introduces around the
            // emphasis markers.
            Block::Inline(before, mid, after) => {
                out.push(format!("{before} *{mid}* {after}"))
            }
            Block::Code(text) => out.push(format!("`{text}`")),
            Block::Pre(text) => {
                out.push("```".to_string());
                out.push(text.clone());
                out.push("```".to_string());
            }
            Block::Table(rows) => {
                let width = rows.iter().map(Vec::len).max().unwrap_or(0);
                for (i, row) in rows.iter().enumerate() {
                    let cells: Vec<String> = (0..width)
                        .map(|c| row.get(c).cloned().unwrap_or_default())
                        .collect();
                    out.push(format!("| {} |", cells.join(" | ")));
                    if i == 0 {
                        let sep: Vec<&str> = vec!["---"; width];
                        out.push(format!("| {} |", sep.join(" | ")));
                    }
                }
            }
            Block::Img(src, alt) => out.push(format!("![{alt}]({src})")),
            Block::Hr => out.push("---".to_string()),
            // Boilerplate never reaches the output.
            Block::Noise(_, _) => {}
        }
    }
    // The pipeline collapses runs of two or more spaces into one.
    out.iter().map(|l| collapse_spaces(l)).collect()
}

/// Collapse runs of two or more spaces into a single space.
fn collapse_spaces(line: &str) -> String {
    let mut out = String::with_capacity(line.len());
    let mut prev_space = false;
    for c in line.chars() {
        if c == ' ' {
            if !prev_space {
                out.push(' ');
                prev_space = true;
            }
        } else {
            out.push(c);
            prev_space = false;
        }
    }
    out
}

/// Make every block's text unique so the deduplication pass (which drops
/// repeated blocks over 20 characters) cannot hide a fidelity bug.
fn uniquify(mut blocks: Vec<Block>) -> Vec<Block> {
    for (i, block) in blocks.iter_mut().enumerate() {
        let suffix = format!(" {i}");
        match block {
            Block::H(_, t)
            | Block::Para(t)
            | Block::Quote(t)
            | Block::Strong(t)
            | Block::Em(t)
            | Block::Code(t)
            | Block::Pre(t)
            | Block::Link(t, _) => t.push_str(&suffix),
            Block::Ul(items) | Block::Ol(items) => {
                if let Some(last) = items.last_mut() {
                    last.push_str(&suffix);
                }
            }
            Block::Table(rows) => {
                if let Some(last) = rows.last_mut().and_then(|r| r.last_mut()) {
                    last.push_str(&suffix);
                }
            }
            Block::Img(_, alt) => alt.push_str(&suffix),
            Block::Inline(_, _, after) => after.push_str(&suffix),
            Block::Hr => {}
            Block::Noise(_, marker) => marker.push_str(&suffix),
        }
    }
    blocks
}

// ---------------------------------------------------------------------------
// Output inspectors (independent of the implementation)
// ---------------------------------------------------------------------------

/// Non-empty, trimmed lines of a Markdown document.
fn content_lines(md: &str) -> Vec<String> {
    md.lines()
        .map(|l| l.trim().to_string())
        .filter(|l| !l.is_empty())
        .collect()
}

/// Heading levels of a Markdown document, found by scanning lines.
/// Setext (`text` + `===`/`---`) and ATX (`### text`) are both recognized.
/// Lines inside fenced code blocks are ignored.
fn heading_levels(md: &str) -> Vec<u8> {
    let lines: Vec<&str> = md.lines().collect();
    let mut levels = Vec::new();
    let mut in_fence = false;
    for (i, line) in lines.iter().enumerate() {
        let trimmed = line.trim_end();
        if trimmed.trim_start().starts_with("```") {
            in_fence = !in_fence;
            continue;
        }
        if in_fence || trimmed.is_empty() {
            continue;
        }
        // Setext heading: the next line is an underline of `=` or `-`.
        if let Some(next) = lines.get(i + 1) {
            let next = next.trim();
            let underline = if next.len() >= 3 && next.chars().all(|c| c == '=') {
                Some(1)
            } else if next.len() >= 3 && next.chars().all(|c| c == '-') {
                Some(2)
            } else {
                None
            };
            if let Some(level) = underline {
                levels.push(level);
                continue;
            }
        }
        // ATX heading: 1–6 `#` followed by a space.
        let hashes = trimmed.chars().take_while(|c| *c == '#').count();
        if (1..=6).contains(&hashes) && trimmed.chars().nth(hashes) == Some(' ') {
            levels.push(hashes as u8);
        }
    }
    levels
}

/// Heading count according to the CommonMark parser — a second, independent
/// detector used to cross-check [`heading_levels`].
fn cmark_heading_count(md: &str) -> usize {
    use pulldown_cmark::{Event, Options, Parser, Tag};
    Parser::new_ext(md, Options::empty())
        .filter(|event| matches!(event, Event::Start(Tag::Heading { .. })))
        .count()
}

/// Structure a CommonMark + GFM parser sees in a Markdown document.
#[derive(Default, Debug, PartialEq)]
struct ParsedStructure {
    headings: usize,
    tables: usize,
    code_blocks: usize,
    list_items: usize,
    emphasis: usize,
}

/// Parse a document with a real Markdown parser (CommonMark + GFM tables).
fn parse_structure(md: &str) -> ParsedStructure {
    use pulldown_cmark::{Event, Options, Parser, Tag};
    let mut structure = ParsedStructure::default();
    for event in Parser::new_ext(md, Options::ENABLE_TABLES) {
        match event {
            Event::Start(Tag::Heading { .. }) => structure.headings += 1,
            Event::Start(Tag::Table(_)) => structure.tables += 1,
            Event::Start(Tag::CodeBlock(_)) => structure.code_blocks += 1,
            // List *items* are counted, not lists: two adjacent lists with
            // the same marker are one list in CommonMark.
            Event::Start(Tag::Item) => structure.list_items += 1,
            Event::Start(Tag::Emphasis) | Event::Start(Tag::Strong) => structure.emphasis += 1,
            _ => {}
        }
    }
    structure
}

/// True when every `<` in the document is Markdown-escaped, i.e. the output
/// cannot smuggle raw HTML into a renderer.
fn angle_brackets_escaped(md: &str) -> bool {
    let bytes = md.as_bytes();
    bytes
        .iter()
        .enumerate()
        .filter(|(_, b)| **b == b'<')
        .all(|(i, _)| i > 0 && bytes[i - 1] == b'\\')
}

/// URLs of every Markdown link and image in the document.
fn link_urls(md: &str) -> Vec<String> {
    let bytes = md.as_bytes();
    let mut urls = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b']' && bytes.get(i + 1) == Some(&b'(')
            && let Some(close) = md[i + 2..].find(')')
        {
            urls.push(md[i + 2..i + 2 + close].to_string());
            i = i + 2 + close + 1;
            continue;
        }
        i += 1;
    }
    urls
}

// ---------------------------------------------------------------------------
// Strategies
// ---------------------------------------------------------------------------

/// Markdown-free text: starts with a letter, then letters/digits and single
/// spaces. No character in this alphabet is rewritten by Markdown escaping.
fn text() -> impl Strategy<Value = String> {
    "[a-zA-Z][a-zA-Z0-9]{0,7}( [a-zA-Z0-9]{1,8}){0,5}"
}

/// A relative URL path with no Markdown-significant characters.
fn href() -> impl Strategy<Value = String> {
    "[a-z]{1,6}/[a-z0-9]{1,6}"
}

/// A single block of a generated document.
fn block() -> impl Strategy<Value = Block> {
    prop_oneof![
        (1u8..=6, text()).prop_map(|(level, t)| {
            let level = match level {
                1 => Level::H1,
                2 => Level::H2,
                3 => Level::H3,
                4 => Level::H4,
                5 => Level::H5,
                _ => Level::H6,
            };
            Block::H(level, t)
        }),
        text().prop_map(Block::Para),
        (text(), href()).prop_map(|(t, h)| Block::Link(t, h)),
        prop::collection::vec(text(), 1..4).prop_map(Block::Ul),
        prop::collection::vec(text(), 1..4).prop_map(Block::Ol),
        text().prop_map(Block::Quote),
        text().prop_map(Block::Strong),
        text().prop_map(Block::Em),
        (text(), text(), text()).prop_map(|(before, mid, after)| {
            Block::Inline(before, mid, after)
        }),
        text().prop_map(Block::Code),
        text().prop_map(Block::Pre),
        (1usize..4, prop::collection::vec(text(), 1..5)).prop_map(
            |(cols, cells): (usize, Vec<String>)| Block::Table(
                cells.chunks(cols).map(|c| c.to_vec()).collect()
            )
        ),
        ("[a-z0-9]{1,6}\\.png", text()).prop_map(|(src, alt)| Block::Img(src, alt)),
        any::<bool>().prop_map(|_| Block::Hr),
        (prop::sample::select(NOISE_TAGS), text()).prop_map(|(tag, marker)| {
            Block::Noise(tag, format!("noise{marker}"))
        }),
    ]
}

/// A whole document.
fn blocks() -> impl Strategy<Value = Vec<Block>> {
    prop::collection::vec(block(), 0..12).prop_map(uniquify)
}

/// Convert with images enabled (the pipeline keeps `<img>` only when asked).
fn convert(html: &str) -> String {
    PageToMarkdown::convert(html, true, false, false, &[]).expect("conversion succeeds")
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(256))]

    // ------------------------------------------------------------------
    // 1. Independent oracle — the conversion contract itself.
    // ------------------------------------------------------------------

    /// ∀ documents. The emitted Markdown equals the reference model, line
    /// for line. This is the executable statement of the conversion
    /// contract: setext/ATX headings, list markers, link syntax, inline
    /// emphasis, code fences, GFM tables, and boilerplate removal.
    #[test]
    fn convert_matches_independent_oracle(blocks in blocks()) {
        let html = render_html(&blocks);
        let expected = model_lines(&blocks);
        let actual = content_lines(&convert(&html));
        prop_assert_eq!(actual, expected, "html: {}", html);
    }

    // ------------------------------------------------------------------
    // 2. Semantic invariants.
    // ------------------------------------------------------------------

    /// ∀ documents. Boilerplate (script/style/nav/footer/aside/noscript/
    /// form/header/comments) never reaches the output.
    #[test]
    fn noise_never_leaks_into_output(blocks in blocks()) {
        let html = render_html(&blocks);
        let out = convert(&html);
        for block in &blocks {
            if let Block::Noise(_, marker) = block {
                prop_assert!(!out.contains(marker.as_str()), "noise leaked: {marker}");
            }
        }
    }

    /// ∀ documents. Every piece of content text is still readable in the
    /// Markdown output — extraction fidelity, the property the whole tool
    /// exists to provide.
    #[test]
    fn content_text_survives_conversion(blocks in blocks()) {
        let html = render_html(&blocks);
        let out = convert(&html);
        for block in &blocks {
            for text in block.content_texts() {
                prop_assert!(out.contains(text), "content lost: {text}");
            }
        }
    }

    /// ∀ documents. Heading levels appear in source order, unchanged.
    #[test]
    fn heading_order_is_preserved(blocks in blocks()) {
        let html = render_html(&blocks);
        let out = convert(&html);
        let expected: Vec<u8> = blocks
            .iter()
            .filter_map(|b| match b {
                Block::H(level, _) => Some(level.number()),
                _ => None,
            })
            .collect();
        prop_assert_eq!(heading_levels(&out), expected, "html: {}", html);
    }

    /// ∀ documents. Table rows and list items survive with the right count.
    #[test]
    fn structure_counts_are_preserved(blocks in blocks()) {
        let html = render_html(&blocks);
        let out = convert(&html);

        let expected_bullets: usize = blocks
            .iter()
            .map(|b| match b {
                Block::Ul(items) => items.len(),
                _ => 0,
            })
            .sum();
        let expected_numbered: usize = blocks
            .iter()
            .map(|b| match b {
                Block::Ol(items) => items.len(),
                _ => 0,
            })
            .sum();
        let expected_rows: usize = blocks
            .iter()
            .map(|b| match b {
                Block::Table(rows) => rows.len() + 1, // rows + GFM separator
                _ => 0,
            })
            .sum();

        let bullets = out.lines().filter(|l| l.starts_with("* ")).count();
        let numbered = out
            .lines()
            .filter(|l| {
                let digits: String = l.chars().take_while(char::is_ascii_digit).collect();
                !digits.is_empty() && l[digits.len()..].starts_with(". ")
            })
            .count();
        let rows = out.lines().filter(|l| l.starts_with('|')).count();

        prop_assert_eq!(bullets, expected_bullets, "html: {}", html);
        prop_assert_eq!(numbered, expected_numbered, "html: {}", html);
        prop_assert_eq!(rows, expected_rows, "html: {}", html);
    }

    /// ∀ documents. The output is structurally sound: balanced code fences,
    /// two independent heading detectors agree, no raw HTML can leak, and no
    /// line carries trailing whitespace.
    #[test]
    fn output_is_structurally_valid(blocks in blocks()) {
        let html = render_html(&blocks);
        let out = convert(&html);

        let fences = out.lines().filter(|l| l.trim_start().starts_with("```")).count();
        prop_assert_eq!(fences % 2, 0, "unbalanced code fence in: {}", html);

        prop_assert_eq!(
            heading_levels(&out).len(),
            cmark_heading_count(&out),
            "heading detectors disagree for: {}",
            html
        );

        prop_assert!(angle_brackets_escaped(&out), "raw '<' in output for: {}", html);

        for line in out.lines() {
            prop_assert_eq!(line.trim_end(), line, "trailing whitespace for: {}", html);
        }
    }

    /// ∀ documents. A real Markdown parser sees the structure the source
    /// HTML had: every heading, table, code block and list is recognized as
    /// such — not swallowed into a paragraph by a missing blank line.
    #[test]
    fn parser_sees_the_source_structure(blocks in blocks()) {
        let html = render_html(&blocks);
        let out = convert(&html);
        let parsed = parse_structure(&out);

        let expected_headings = blocks
            .iter()
            .filter(|b| matches!(b, Block::H(_, _)))
            .count();
        let expected_tables = blocks
            .iter()
            .filter(|b| matches!(b, Block::Table(_)))
            .count();
        let expected_code_blocks = blocks
            .iter()
            .filter(|b| matches!(b, Block::Pre(_)))
            .count();
        let expected_list_items: usize = blocks
            .iter()
            .map(|b| match b {
                Block::Ul(items) | Block::Ol(items) => items.len(),
                _ => 0,
            })
            .sum();
        let expected_emphasis = blocks
            .iter()
            .filter(|b| matches!(b, Block::Em(_) | Block::Strong(_) | Block::Inline(..)))
            .count();

        prop_assert_eq!(parsed.headings, expected_headings, "html: {}", html);
        prop_assert_eq!(parsed.tables, expected_tables, "html: {}", html);
        prop_assert_eq!(parsed.code_blocks, expected_code_blocks, "html: {}", html);
        prop_assert_eq!(parsed.list_items, expected_list_items, "html: {}", html);
        // Intraword emphasis (`called*branches*`) is not rendered by
        // CommonMark — the markers would appear literally in the output.
        prop_assert_eq!(parsed.emphasis, expected_emphasis, "html: {}", html);
    }

    /// ∀ documents. The plain-text projection keeps every word.
    #[test]
    fn plain_text_preserves_words(blocks in blocks()) {
        let html = render_html(&blocks);
        let plain = PageToMarkdown::to_plain_text(&convert(&html));
        for block in &blocks {
            for text in block.content_texts() {
                for word in text.split_whitespace() {
                    prop_assert!(plain.contains(word), "word lost: {word}");
                }
            }
        }
    }

    /// ∀ documents. The TEI/XML exports keep the paragraph structure: one
    /// `<p>` per block, not one `<p>` for the whole page (SPEC: "plain-text
    /// paragraphs in `div type="entry"`").
    #[test]
    fn tei_and_xml_export_one_paragraph_per_block(blocks in blocks()) {
        let html = render_html(&blocks);
        let plain = PageToMarkdown::to_plain_text(&convert(&html));
        let expected = plain.split("\n\n").filter(|p| !p.trim().is_empty()).count();

        let meta = PageMetadata::default();
        let tei = meta.to_tei(BASE, &plain);
        let xml = meta.to_xml(BASE, &plain);

        // Count only the body paragraphs — the TEI header carries a static
        // `<p>` of its own.
        let tei_body = tei.split("<div type=\"entry\">").nth(1).unwrap_or("");
        let xml_body = xml.split("<main>").nth(1).unwrap_or("");

        prop_assert_eq!(
            tei_body.matches("<p>").count(),
            expected,
            "tei paragraph count for: {}",
            html
        );
        prop_assert_eq!(
            xml_body.matches("<p>").count(),
            expected,
            "xml paragraph count for: {}",
            html
        );
    }

    // ------------------------------------------------------------------
    // 3. Option contracts.
    // ------------------------------------------------------------------

    /// ∀ documents. `include_images` decides whether images (and their alt
    /// text) reach the output.
    #[test]
    fn image_option_contract(blocks in blocks()) {
        let html = render_html(&blocks);
        let off = PageToMarkdown::convert(&html, false, false, false, &[]).unwrap();
        let on = convert(&html);
        for block in &blocks {
            if let Block::Img(src, alt) = block {
                prop_assert!(on.contains(&format!("![{alt}]({src})")), "image missing");
                prop_assert!(!off.contains(&format!("![{alt}]")), "image survived");
                prop_assert!(!off.contains(alt.as_str()), "alt text leaked");
            }
        }
    }

    /// ∀ documents. `include_links` decides whether link syntax survives;
    /// the label text survives either way.
    #[test]
    fn link_option_contract(blocks in blocks()) {
        let html = render_html(&blocks);
        let with = convert(&html);
        let without = PageToMarkdown::convert_with(
            &html,
            &ConvertOptions {
                include_links: false,
                ..Default::default()
            },
            &[],
        )
        .unwrap();
        for block in &blocks {
            if let Block::Link(text, href) = block {
                prop_assert!(with.contains(&format!("[{text}]({href})")), "link missing");
                prop_assert!(!without.contains("]("), "link syntax survived");
                prop_assert!(without.contains(text.as_str()), "link text lost");
            }
        }
    }

    /// ∀ documents. `include_tables` decides whether table syntax survives.
    #[test]
    fn table_option_contract(blocks in blocks()) {
        let html = render_html(&blocks);
        let without = PageToMarkdown::convert_with(
            &html,
            &ConvertOptions {
                include_tables: false,
                ..Default::default()
            },
            &[],
        )
        .unwrap();
        for line in without.lines() {
            prop_assert!(!line.trim_start().starts_with('|'), "table survived");
        }
    }

    /// ∀ documents. `keep_header` decides whether `<header>` content is
    /// dropped or kept.
    #[test]
    fn header_option_contract(marker in text()) {
        let marker = format!("zzheader{marker}");
        let html = format!("<header>{marker}</header><p>body</p>");
        let dropped = PageToMarkdown::convert(&html, true, false, false, &[]).unwrap();
        let kept = PageToMarkdown::convert(&html, true, true, false, &[]).unwrap();
        prop_assert!(!dropped.contains(&marker), "header survived");
        prop_assert!(kept.contains(&marker), "header dropped");
    }

    // ------------------------------------------------------------------
    // 4. Algebraic laws.
    // ------------------------------------------------------------------

    /// ∀ documents. Conversion is a function: same input, same output.
    #[test]
    fn conversion_is_deterministic(blocks in blocks()) {
        let html = render_html(&blocks);
        let first = convert(&html);
        let second = convert(&html);
        prop_assert_eq!(first, second);
    }

    /// ∀ documents. The plain-text projection is stable under re-projection:
    /// the word sequence survives unchanged. (Whitespace may differ — a soft
    /// line break becomes a space — but no word is lost, added or reordered.)
    #[test]
    fn plain_text_projection_is_stable(blocks in blocks()) {
        let html = render_html(&blocks);
        let once = PageToMarkdown::to_plain_text(&convert(&html));
        let twice = PageToMarkdown::to_plain_text(&once);
        let first_words: Vec<&str> = once.split_whitespace().collect();
        let second_words: Vec<&str> = twice.split_whitespace().collect();
        prop_assert_eq!(first_words, second_words, "html: {}", html);
    }

    /// ∀ documents. Link absolutization is idempotent and leaves no relative
    /// URL behind.
    #[test]
    fn link_absolutization_is_idempotent(blocks in blocks()) {
        let html = render_html(&blocks);
        let once = PageToMarkdown::absolutize_links(&convert(&html), BASE);
        let twice = PageToMarkdown::absolutize_links(&once, BASE);
        let urls = link_urls(&once);
        prop_assert_eq!(once, twice, "html: {}", html);
        for url in urls {
            prop_assert!(
                url.starts_with("https://example.com") || url.starts_with('#'),
                "relative URL survived: {url}"
            );
        }
    }
}
