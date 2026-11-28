//! Property-based tests (proptest): universally-quantified invariants checked
//! over generated inputs — the executable counterpart of a formal specification.
//! Each property names a contract the implementation must satisfy for EVERY
//! input in the domain, not just the examples in unit tests.

use proptest::prelude::*;
use web2md::*;

// ---------------------------------------------------------------------------
// Strategies
// ---------------------------------------------------------------------------

/// Arbitrary input, bounded so tests stay fast.
fn any_input() -> impl Strategy<Value = String> {
    any::<String>().prop_map(|mut s| {
        s.truncate(2000);
        s
    })
}

/// HTML-ish documents built from realistic fragments — exercises the parser
/// with structure, not just noise.
fn htmlish() -> impl Strategy<Value = String> {
    prop::collection::vec(
        prop::sample::select(vec![
            "<p>para text</p>",
            "<a href=\"/rel\">link</a>",
            "<a href=\"#frag\">frag</a>",
            "<img src=\"/i.png\" alt=\"a\">",
            "<h1>Title</h1>",
            "<h2>Sub</h2>",
            "<div class=\"cookie-banner\">x</div>",
            "<script>var a=1;</script>",
            "<style>.a{color:red}</style>",
            "<table><tr><th>h</th></tr><tr><td>1</td></tr></table>",
            "<ul><li>one<li>two</ul>",
            "<ol><li>one</li></ol>",
            "<em>em</em><strong>b</strong><code>c</code>",
            "<pre><code class=\"language-rust\">fn x(){}</code></pre>",
            "<dl><dt>term</dt><dd>def</dd></dl>",
            "<!-- comment -->",
            "&amp; &lt; &#233; &nbsp;",
            "<video src=\"/v.mp4\"></video>",
            "<audio src=\"/a.mp3\"></audio>",
            "<iframe src=\"/frame\"></iframe>",
            "<nav>nav</nav><footer>f</footer>",
            "plain text & < > ' \" chars",
        ]),
        0..25,
    )
    .prop_map(|v| v.concat())
}

/// Markdown-ish line, including lines that start with diff markers (`-`, `+`)
/// — the adversarial case for `summarize`.
fn md_line() -> impl Strategy<Value = String> {
    prop_oneof![
        "[a-zA-Z0-9 ,.]{0,40}",
        "-[a-z0-9 ]{0,30}",
        "--[a-z0-9 ]{0,20}",
        "---{0,2}",
        "\\+[a-z0-9 ]{0,30}",
        "\\+\\+[a-z0-9 ]{0,20}",
        "#{1,6} [a-z ]{0,20}",
        "!\\[[a-z]*\\]\\([a-z0-9/.-]*\\)",
        "\\[[a-z]*\\]\\([a-z0-9/.#:-]*\\)",
    ]
}

fn md_doc() -> impl Strategy<Value = String> {
    prop::collection::vec(md_line(), 0..40).prop_map(|lines| lines.join("\n"))
}

/// Words and spaces — prose guaranteed to contain no Markdown/HTML syntax.
fn plain_words() -> impl Strategy<Value = String> {
    "[a-zA-Z0-9]+( [a-zA-Z0-9]+){0,30}"
}

const BASE: &str = "https://example.com/dir/page";

proptest! {
    #![proptest_config(ProptestConfig::with_cases(256))]

    // ------------------------------------------------------------------
    // Totality: conversion and extraction never panic on arbitrary input.
    // ------------------------------------------------------------------

    #[test]
    fn convert_is_total_on_arbitrary_input(input in any_input()) {
        let _ = PageToMarkdown::convert(&input, false, false, false, &[]);
        let _ = PageToMarkdown::convert(&input, true, true, true, &[]);
    }

    #[test]
    fn convert_is_total_on_htmlish(input in htmlish()) {
        let _ = PageToMarkdown::convert(&input, true, false, false, &[]);
    }

    #[test]
    fn extractors_are_total(input in htmlish()) {
        let _ = extract_links(&input, BASE);
        let _ = extract_images(&input, BASE);
        let _ = extract_videos(&input, BASE);
        let _ = extract_audios(&input, BASE);
        let _ = extract_attributes(&input, &["a:href".to_string(), "img:src".to_string()]);
        let _ = extract_breadcrumbs(&input, BASE);
        let _ = extract_menu(&input);
        let _ = extract_product(&input);
        let _ = extract_meta_dump(&input);
        let _ = extract_branding(&input);
        let _ = extract_recipe(&input);
        let _ = extract_faq(&input);
        let _ = extract_job(&input);
        let _ = extract_event(&input);
        let _ = extract_howto(&input);
        let _ = extract_person(&input);
        let _ = extract_organization(&input);
        let _ = extract_metadata(&input);
        let _ = parse_sitemap_urls(&input);
        let _ = parse_ddg_results(&input);
    }

    // ------------------------------------------------------------------
    // Truncation contracts.
    // ------------------------------------------------------------------

    /// Input already within budget is returned verbatim.
    #[test]
    fn truncate_by_tokens_short_input_unchanged(
        md in any_input(),
        tokens in 1usize..4000,
    ) {
        if md.len() <= tokens * 4 {
            prop_assert_eq!(truncate_by_tokens(&md, tokens), md);
        }
    }

    /// Output never exceeds budget plus the trailing marker.
    #[test]
    fn truncate_by_tokens_respects_budget(
        md in any_input(),
        tokens in 0usize..2000,
    ) {
        let out = truncate_by_tokens(&md, tokens);
        let target = tokens * 4;
        if md.len() > target {
            prop_assert!(out.len() <= target + "\n\n[truncated]".len() + 1,
                "out.len()={} target={} md.len()={}", out.len(), target, md.len());
        }
    }

    /// Byte-truncation must snap to a UTF-8 boundary — never panic, never split
    /// a multi-byte char. Contract: no panic; body is a prefix of the input.
    #[test]
    fn truncate_with_marker_is_char_boundary_safe(
        text in any_input(),
        max in 0usize..3000,
    ) {
        let out = truncate_with_marker(&text, max);
        if text.len() <= max {
            prop_assert_eq!(out, text);
        } else {
            prop_assert!(out.ends_with("\n\n[truncated]"));
            let body = &out[..out.len() - "\n\n[truncated]".len()];
            prop_assert!(text.starts_with(body));
            prop_assert!(body.len() <= max);
        }
    }

    // ------------------------------------------------------------------
    // PII redaction.
    // ------------------------------------------------------------------

    #[test]
    fn redact_removes_generated_email(
        local in "[a-z0-9._%+-]{1,20}",
        domain in "[a-z0-9-]{1,12}\\.[a-z]{2,4}",
    ) {
        let email = format!("{local}@{domain}");
        let out = redact_pii(&format!("Contact {email} for info"));
        prop_assert!(out.contains("[REDACTED_EMAIL]"));
        prop_assert!(!out.contains(&email));
    }

    /// PII-free prose is returned verbatim (letters, spaces, dots only — no
    /// digits or symbols any pattern could match).
    #[test]
    fn redact_clean_prose_unchanged(text in "[a-zA-Z ,.]{0,300}") {
        prop_assert_eq!(redact_pii(&text), text);
    }

    // ------------------------------------------------------------------
    // Diff contracts.
    // ------------------------------------------------------------------

    /// Identical inputs produce zero changes.
    #[test]
    fn diff_identical_inputs_have_no_changes(md in md_doc()) {
        let (added, removed) = summarize(&diff_markdown("a", &md, "b", &md));
        prop_assert_eq!((added, removed), (0, 0));
    }

    /// Deleting exactly one line yields exactly one removal — even when that
    /// line's content starts with `-` (the `---`/`-foo` adversarial case).
    ///
    /// Guard: the edit must shorten the document by exactly one line. Joining
    /// lines is not the inverse of splitting them (removing the last line of
    /// `["", "-"]` yields `""`, which has *no* lines), so the precondition is
    /// stated on the document, not on the line vector.
    #[test]
    fn diff_counts_deleted_line_even_when_dashed(
        lines in prop::collection::vec(md_line(), 1..30),
        idx in any::<prop::sample::Index>(),
    ) {
        let i = idx.index(lines.len());
        let a = lines.join("\n");
        let b: Vec<String> = lines.iter().enumerate()
            .filter(|(j, _)| *j != i)
            .map(|(_, l)| l.clone())
            .collect();
        let b = b.join("\n");
        if a.lines().count() != b.lines().count() + 1 {
            return Ok(());
        }
        let (added, removed) = summarize(&diff_markdown("a", &a, "b", &b));
        prop_assert_eq!((added, removed), (0, 1));
    }

    /// Inserting exactly one line yields exactly one addition — even when the
    /// inserted line's content starts with `+`.
    ///
    /// Guard: as above, the edit must lengthen the document by exactly one
    /// line.
    #[test]
    fn diff_counts_inserted_line_even_when_plussed(
        lines in prop::collection::vec(md_line(), 0..30),
        extra in md_line(),
        idx in any::<prop::sample::Index>(),
    ) {
        let i = idx.index(lines.len() + 1);
        let a = lines.join("\n");
        let mut b = lines.clone();
        b.insert(i, extra);
        let b = b.join("\n");
        if b.lines().count() != a.lines().count() + 1 {
            return Ok(());
        }
        let (added, removed) = summarize(&diff_markdown("a", &a, "b", &b));
        prop_assert_eq!((added, removed), (1, 0));
    }

    /// Conservation: added - removed == b.len - a.len for ALL inputs. Any line
    /// the differ emits must be counted — this is the strongest check on
    /// `summarize`'s marker parsing.
    #[test]
    fn diff_change_counts_conserve(a in md_doc(), b in md_doc()) {
        let (added, removed) = summarize(&diff_markdown("a", &a, "b", &b));
        let a_lines = a.lines().count() as i64;
        let b_lines = b.lines().count() as i64;
        prop_assert_eq!(added as i64 - removed as i64, b_lines - a_lines);
    }

    // ------------------------------------------------------------------
    // URL normalization & crawl filters.
    // ------------------------------------------------------------------

    /// Normalization is idempotent: normalize∘normalize == normalize.
    #[test]
    fn normalize_crawl_url_idempotent(
        path in "/[a-z0-9/_-]{0,30}",
        frag in prop::option::of("#[a-z0-9]{1,10}"),
    ) {
        let href = format!("https://example.com{path}{}", frag.unwrap_or_default());
        if let Some(u) = normalize_crawl_url(&href, BASE) {
            let re = normalize_crawl_url(&u, BASE);
            prop_assert_eq!(re.as_deref(), Some(u.as_str()));
        }
    }

    /// Normalized URLs never carry a fragment.
    #[test]
    fn normalize_crawl_url_strips_fragments(
        path in "/[a-z0-9/_-]{0,30}",
        frag in "#[a-z0-9?&=]{1,15}",
    ) {
        if let Some(u) = normalize_crawl_url(&format!("https://example.com{path}{frag}"), BASE) {
            prop_assert!(!u.contains('#'));
        }
    }

    /// Non-fetchable schemes and empty/anchor hrefs are always rejected.
    #[test]
    fn normalize_crawl_url_rejects_non_http(
        tail in "[a-z0-9@.]{0,20}",
        which in 0usize..5,
    ) {
        let href = match which {
            0 => format!("#{tail}"),
            1 => format!("mailto:{tail}"),
            2 => format!("tel:{tail}"),
            3 => format!("javascript:{tail}"),
            _ => String::new(),
        };
        prop_assert_eq!(normalize_crawl_url(&href, BASE), None);
    }

    /// Empty filter lists allow every parseable URL (host starts with a
    /// valid alnum char so the generated URL always parses).
    #[test]
    fn path_allowed_empty_filters_allow(
        url in "https?://[a-z0-9][a-z0-9-]{0,9}(\\.[a-z]{2,4})?(/[a-z0-9/_-]*)?",
    ) {
        prop_assert!(path_allowed(&url, &[], &[]));
    }

    /// An exclude prefix always wins when the path starts with it.
    #[test]
    fn path_allowed_excludes_win(
        tail in "[a-z0-9/_-]{0,20}",
    ) {
        let url = format!("https://example.com/private/{tail}");
        prop_assert!(!path_allowed(&url, &[], &["/private".to_string()]));
    }

    /// Every discovered same-origin link shares the origin.
    #[test]
    fn same_origin_links_stay_on_origin(path in "/[a-z0-9/_-]{0,30}") {
        let html = format!(
            "<a href=\"{path}\">x</a><a href=\"https://other.com/y\">y</a><a href=\"mailto:a@b\">m</a>"
        );
        let root = url::Url::parse("https://example.com").unwrap();
        for link in same_origin_links(&html, "https://example.com/p", &root) {
            prop_assert!(link.starts_with("https://example.com"));
        }
    }

    // ------------------------------------------------------------------
    // Metadata signals.
    // ------------------------------------------------------------------

    /// Fingerprint is deterministic and always a 16-char hex string.
    #[test]
    fn fingerprint_deterministic_hex(text in any_input()) {
        let fp = content_fingerprint(&text);
        prop_assert_eq!(fp.len(), 16);
        prop_assert!(fp.chars().all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase()));
        prop_assert_eq!(content_fingerprint(&text), fp);
    }

    /// Token-free input fingerprints to all zeros.
    #[test]
    fn fingerprint_empty_is_zero(text in "\\s*") {
        prop_assert_eq!(content_fingerprint(&text), "0000000000000000");
    }

    /// Reading time: 0 words → 0; otherwise ≥1 and w ∈ ((m-1)*200, m*200].
    #[test]
    fn reading_time_bounds(words in 0usize..100_000) {
        let m = estimate_reading_time_minutes(words);
        if words == 0 {
            prop_assert_eq!(m, 0);
        } else {
            prop_assert!(m >= 1);
            prop_assert!((m as usize) * 200 >= words);
            prop_assert!(((m - 1) as usize) * 200 < words);
        }
    }

    /// ISO 639-1 and 639-3 codes for the same language match, case- and
    /// region-insensitive.
    #[test]
    fn language_matches_iso_equivalents(
        short in prop::sample::select(vec!["en", "de", "fr", "es", "it", "pt"]),
        suffix in prop::option::of("[-_][a-zA-Z]{2}"),
    ) {
        let actual = format!("{short}{}", suffix.unwrap_or_default());
        let long = match short {
            "en" => "eng", "de" => "deu", "fr" => "fra",
            "es" => "spa", "it" => "ita", _ => "por",
        };
        prop_assert!(language_matches(Some(&actual), long));
        prop_assert!(language_matches(Some(&actual.to_uppercase()), short));
    }

    /// Extraction quality is always a probability.
    #[test]
    fn extraction_quality_in_unit_interval(html in htmlish(), md in any_input()) {
        let q = PageToMarkdown::extraction_quality(&html, &md);
        prop_assert!((0.0..=1.0).contains(&q));
    }

    /// Page type is always one of the four known classes.
    #[test]
    fn detect_page_type_known(html in htmlish()) {
        let t = PageToMarkdown::detect_page_type(&html);
        prop_assert!(["article", "forum", "product", "page"].contains(&t));
    }

    /// Detected language codes are lowercase ASCII.
    #[test]
    fn detected_language_is_lowercase_ascii(text in "[a-zA-Z ,.]{50,300}") {
        if let Some(code) = detect_content_language(&text) {
            prop_assert!(code.chars().all(|c| c.is_ascii_lowercase()));
            prop_assert!(code.len() >= 2);
        }
    }

    // ------------------------------------------------------------------
    // Link resolution.
    // ------------------------------------------------------------------

    /// Relative links resolve against the base; anchors pass through.
    /// Path starts with a non-`/` char so it can't form a protocol-relative URL.
    #[test]
    fn absolutize_links_resolves_relative(
        path in "[a-z0-9_-][a-z0-9/_-]{0,19}",
    ) {
        let md = format!("[t](/{path}) [a](#{path})");
        let out = PageToMarkdown::absolutize_links(&md, "https://example.com/d/p");
        let abs = format!("](https://example.com/{path})");
        let frag = format!("](#{path})");
        prop_assert!(out.contains(&abs));
        prop_assert!(out.contains(&frag));
    }

    /// An unparseable base URL leaves the document untouched.
    #[test]
    fn absolutize_links_bad_base_is_identity(md in md_doc()) {
        prop_assert_eq!(PageToMarkdown::absolutize_links(&md, "not a url"), md);
    }

    /// Link extraction produces unique, absolute, non-empty URLs.
    #[test]
    fn extract_links_unique_and_absolute(paths in prop::collection::vec("[a-z0-9/]{1,15}", 0..10)) {
        let html: String = paths.iter()
            .flat_map(|p| [format!("<a href=\"{p}\">x</a>"), format!("<a href=\"/{p}\">y</a>")])
            .collect();
        let links = extract_links(&html, BASE);
        let urls: Vec<&str> = links.iter().map(|l| l.url.as_str()).collect();
        let mut deduped = urls.clone();
        deduped.sort();
        deduped.dedup();
        prop_assert_eq!(urls.len(), deduped.len(), "duplicate URLs in output");
        for u in urls {
            prop_assert!(url::Url::parse(u).is_ok() || !u.starts_with('#') && u.contains("://"));
        }
    }

    // ------------------------------------------------------------------
    // Plain text & feed rendering.
    // ------------------------------------------------------------------

    /// Markdown-free single-line prose survives to_plain_text verbatim.
    #[test]
    fn plain_text_roundtrips_prose(text in plain_words()) {
        prop_assert_eq!(PageToMarkdown::to_plain_text(&text), text);
    }

    /// Atom output is well-formed XML: no unescaped `&` survives.
    #[test]
    fn atom_feed_escapes_ampersands(
        title in "[a-zA-Z0-9 &<>'\"]{0,40}",
        path in "/[a-z0-9&=_-]{0,20}",
    ) {
        let entries = vec![AtomEntry {
            url: format!("https://example.com{path}"),
            title,
            summary: None,
            updated: None,
        }];
        let out = to_atom_feed("https://example.com/feed", Some("T&F"), &entries);
        let stripped = out
            .replace("&amp;", "").replace("&lt;", "")
            .replace("&gt;", "").replace("&quot;", "")
            .replace("&apos;", "");
        prop_assert!(!stripped.contains('&'), "unescaped & in Atom output");
    }

    /// RSS output is well-formed XML: no unescaped `&` survives.
    #[test]
    fn rss_feed_escapes_ampersands(
        title in "[a-zA-Z0-9 &<>'\"]{0,40}",
        path in "/[a-z0-9&=_-]{0,20}",
    ) {
        let entries = vec![RssEntry {
            url: format!("https://example.com{path}"),
            title,
            summary: None,
            updated: None,
        }];
        let out = to_rss_feed("https://example.com/rss", Some("T&F"), &entries);
        let stripped = out
            .replace("&amp;", "").replace("&lt;", "")
            .replace("&gt;", "").replace("&quot;", "")
            .replace("&apos;", "");
        prop_assert!(!stripped.contains('&'), "unescaped & in RSS output");
    }

    /// llms.txt always cites the source and caps links at 50.
    #[test]
    fn llms_txt_shape(
        links in prop::collection::vec(
            ("[a-z ]{1,15}", "/[a-z0-9/_-]{0,15}"), 0..80),
    ) {
        let link_entries: Vec<(String, String)> = links.into_iter()
            .map(|(t, p)| (format!("https://example.com{p}"), t))
            .collect();
        let out = to_llms_txt(
            "https://example.com",
            Some("Some Title"),
            Some("desc"),
            &link_entries,
        );
        prop_assert!(out.contains("# Some Title"));
        prop_assert!(out.contains("Source: https://example.com"));
        prop_assert!(out.matches("- [").count() <= 50);
    }

    // ------------------------------------------------------------------
    // Summaries & topics.
    // ------------------------------------------------------------------

    /// max_sentences = 0 always yields None; a doc whose sentence count fits
    /// the budget is returned verbatim (single-sentence docs have a stable count).
    #[test]
    fn extract_summary_zero_and_fits(
        sent in "[A-Z][a-z ]{5,30}\\.",
        extra in prop::collection::vec("[A-Z][a-z ]{5,30}\\.", 0..8),
        max in 0usize..15,
    ) {
        if max == 0 {
            prop_assert_eq!(extract_summary(&sent, max, None), None);
        } else {
            // One sentence always fits a nonzero budget → verbatim.
            let single = extract_summary(&sent, max, None);
            prop_assert_eq!(single.as_deref(), Some(sent.as_str()));
            // Any result for a multi-sentence doc is non-empty.
            let md = extra.join(" ");
            if let Some(out) = extract_summary(&md, max, None) {
                prop_assert!(!out.trim().is_empty());
            }
        }
    }

    /// A paragraph containing the query token is selected; non-matching
    /// paragraphs are excluded.
    #[test]
    fn extract_topic_selects_matching_paragraph(
        hit in "[a-z ]{5,40}",
        miss in "[0-9 ]{5,40}",
    ) {
        let md = format!("paragraph about rust here {hit}\n\n{miss} no match tokens");
        let out = extract_topic(&md, "rust", None);
        prop_assert!(out.is_some());
        let out = out.unwrap();
        prop_assert!(out.contains(&hit));
        prop_assert!(!out.contains("no match tokens"));
    }

    /// base64-image stripping is idempotent.
    #[test]
    fn remove_base64_images_idempotent(md in md_doc()) {
        let once = remove_base64_images(&md);
        prop_assert_eq!(remove_base64_images(&once), once);
    }

    // ------------------------------------------------------------------
    // BM25 corpus (filesystem round-trip).
    // ------------------------------------------------------------------

    /// Querying a built index yields scores sorted descending, within limit,
    /// strictly positive, and only over indexed files.
    #[test]
    fn corpus_query_invariants(
        docs in prop::collection::vec(
            ("[a-z]{3,8}", "[a-z ]{10,80}"), 1..6),
        needle in "[a-z]{4,8}",
    ) {
        static COUNTER: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        let dir = std::env::temp_dir().join(format!(
            "web2md-prop-{}-{}", std::process::id(), COUNTER.fetch_add(1, std::sync::atomic::Ordering::SeqCst)));
        std::fs::create_dir_all(&dir).unwrap();
        let mut names = Vec::new();
        for (i, (name, body)) in docs.iter().enumerate() {
            let fname = format!("{i}-{name}.md");
            // Every doc contains the needle so all are queryable.
            std::fs::write(dir.join(&fname), format!("{body} {needle}")).unwrap();
            names.push(fname);
        }
        build_index(&dir, None).unwrap();
        let hits = query_index(&dir, &needle, 10).unwrap();
        prop_assert!(hits.len() <= 10);
        for w in hits.windows(2) {
            prop_assert!(w[0].score >= w[1].score, "scores not descending");
        }
        for h in &hits {
            prop_assert!(h.score > 0.0);
            prop_assert!(names.contains(&h.path));
        }
        let _ = std::fs::remove_dir_all(&dir);
    }
}
