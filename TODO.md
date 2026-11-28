# TODO

## Done

- [x] Project scaffold (workspace, crate, deps)
- [x] Competitive intelligence v1: compared HTML-to-Markdown tools (Readability.js, etc.); in-house converter retained
- [x] Competitive intelligence v2: brainstormed vs Firecrawl + Context7 (see Brainstorming v2)
- [x] Browser module: HTTP fetch with mock tests
- [x] Markdown module: HTML-to-Markdown conversion
- [x] MCP server module: JSON-RPC request/response types
- [x] CLI: `fetch`, `browse`, and `mcp` subcommands
- [x] README, SPEC, ARCHITECTURE docs
- [x] Integration test: end-to-end fetch → markdown flow
- [x] Fix build: removed unused `reqwest/cookies` feature (broke with `time` 0.3.52)
- [x] Fix `PageToMarkdown`: actually strip `<script>` and `<style>` blocks
- [x] Add `--timeout` CLI flag
- [x] Respect `include_images` flag (emit Markdown image references)
- [x] Cookie jar support for authenticated pages (`--cookie`)
- [x] Custom headers via CLI (`--header`)
- [x] `--format` CLI option: `markdown` (default) or `html` raw
- [x] `--render` flag: ANSI terminal rendering of Markdown (colors, bold, underlined links)
- [x] `browse` subcommand: interactive Lynx-like terminal browser with back/forward history and link navigation
- [x] TUI browser v2: paged viewport (Space/-/j/k/g/G), in-page search (/pat, n/N), save page as .md (s), bookmarks (a/v → ~/.web2md/bookmarks.txt), link list (L), URL copy via OSC 52 (y), reload (r), raw/ansi view toggle (m), help (?) — zero new dependencies
- [x] Default command: passing a URL directly launches `browse` mode
- [x] Strip `<iframe>` tags from HTML before Markdown conversion
- [x] Inline iframe content: fetch `src` and consolidate into parent page
- [x] Table rendering: box-drawing characters for terminal display
- [x] Numbered links in browse mode: `[N]` prefix before each link
- [x] Fix empty-text links not getting numbered
- [x] Fix raw `[text](url)` Markdown links from multi-line converter output
- [x] Rate limiting / polite delay between requests (`--delay` flag)
- [x] Noise tag stripping: `<nav>`, `<footer>`, `<aside>`, `<noscript>`, `<form>`, HTML comments
- [x] Competitive intelligence: compared HTML-to-Markdown tools (Readability.js, etc.); in-house converter retained
- [x] Replace `html2md` dependency with in-house `html_to_md` module
- [x] Code language detection: `<code class="language-xxx">` → ` ```xxx ` fenced blocks
- [x] Deploy release binaries: optimized release profile + GitHub Actions CI/release workflows
- [x] Metadata extraction: meta description, Open Graph description, author in MCP response
- [x] `<header>` tag stripping with `--keep-header` opt-out flag
- [x] Caching layer: in-memory cache with TTL (`--cache-ttl` flag)
- [x] Content hash deduplication: removes duplicate paragraph-level blocks in Markdown output
- [x] Main content extraction: extracts `<article>`, `<main>`, or `[role="main"]` content (`--main-content` flag)
- [x] Readability scoring: text-density and link-density scoring fallback for pages without semantic tags
- [x] Publication date extraction: `<meta property="article:published_time">`, `<time datetime>`, JSON-LD `datePublished`
- [x] `--format json` CLI option: emit structured JSON (markdown + metadata) from CLI, not just MCP
- [x] JSON-LD author extraction: `author` field from JSON-LD blocks (string or `{"name":"..."}` object), as fallback when `<meta name="author">` is absent
- [x] JSON-LD structured data extraction: `image` (og:image or JSON-LD string/object/array) and `headline` (JSON-LD) fields in MCP response and `--format json` output
- [x] Paragraph-level readability scoring: sliding window over `<p>` blocks as fallback when div/section scoring fails
- [x] Comments extraction for forum pages: detects forum/thread pages, extracts author + text + nesting depth, formats as Markdown with blockquotes and indentation
- [x] Site name extraction: `og:site_name` meta tag in MCP response and `--format json` output
- [x] Keywords/tags extraction: `article:tag` meta tags (multiple), `meta name="keywords"` fallback, JSON-LD `keywords` (string or array) fallback
- [x] Link URL absolutization: convert relative URLs to absolute in Markdown output using the page URL as base
- [x] Sitemap discovery: `sitemap` subcommand fetches sitemap.xml and lists URLs
- [x] Batch processing: `batch` subcommand reads URLs from a file (one per line, # comments supported) and converts each to Markdown
- [x] Output to file: `--output` flag on `fetch` writes result to a file instead of stdout; `--output` on `batch` writes to a directory
- [x] YAML frontmatter output: `--frontmatter` flag prepends metadata (title, description, author, date, etc.) as a YAML block at the top of Markdown output
- [x] CSS selector targeting: `--exclude-selector` flag strips HTML elements matching `.class` or `#id` selectors before conversion
- [x] URL blacklist filtering: skip known non-content URLs (ads, tracking pixels, analytics hosts) on iframe inlining, batch processing, and sitemap output; `--no-blacklist` to disable
- [x] Recursive crawl: `--depth N` on `fetch` discovers and converts same-origin linked pages (parallel BFS, 10 concurrent); `--output` writes to a directory
- [x] robots.txt parser: parse and honor Disallow rules and Crawl-delay; off by default, opt-in via `BrowserOptions { respect_robots_txt: true }`
- [x] Custom user blacklist file: load additional URL patterns from `~/.web2md/blacklist.txt` and `--blacklist-file`; `--no-user-blacklist` to skip the default file
- [x] Shared `html_util` module: extracted `find_ci` and HTML entity decoding for the in-house converter
- [x] Markdown control-character escaping in `html_to_md` (list/heading markers in raw text)
- [x] Robust HTML parsing with `scraper` crate (html5ever-based) for malformed/unclosed tags in `html_to_md`
- [x] Plain-text output format (`--format text`) for archival and NLP pipelines
- [x] Trafilatura-style fallback chain: multi-candidate scoring (semantic tags with bonus, block readability, paragraph clustering), best-candidate selection, jusText-style boilerplate paragraph stripping
- [x] Structured content fallback: JSON-LD `articleBody` / `description`, `og:description`, and meta description when main-content heuristics fail
- [x] Shared `html_meta` module: deduplicated JSON-LD and `<meta>` parsing used by `mcp.rs` and structured content fallback in `markdown.rs`
- [x] Extended metadata: excerpt (first substantive paragraph), canonical URL (`og:url` / `<link rel="canonical">`), and language (`html lang`, `og:locale`, JSON-LD `inLanguage`)
- [x] Article categories/sections: `article:section` meta tags and JSON-LD `articleSection` (string or array) in MCP response, `--format json`, and YAML frontmatter
- [x] Codebase audit: unified `PageMetadata` via serde flatten (MCP + CLI JSON), shared meta-property collector / tag stripper / truncate helper, shared `build_browser_options` CLI wiring, removed dead `follow_redirects`
- [x] Dublin Core metadata fallbacks: `DC.title` / `dcterms.title`, `DC.creator` / `dcterms.creator`, `DC.date` / `dcterms.date`, `DC.description` / `dcterms.description`
- [x] Extraction quality score (0.0–1.0) and page-type classification (`article` / `forum` / `product` / `page`) in MCP, `--format json`, and YAML frontmatter
- [x] Dependency trim: remove `whatlang` (stopword heuristic instead); slim `reqwest` to `native-tls`/`http2`/`charset` only
- [x] CSV export (`--format csv`): Trafilatura-style header + row (url, title, author, date, language, page_type, quality, text)
- [x] Page-type extraction profiles: article/product prefer main-content; product keeps images and appends JSON-LD details; forum keeps full thread + comments
- [x] XML-TEI export (`--format tei`): Trafilatura-style `TEI` document with `teiHeader` metadata and `div type="entry"` body paragraphs
- [x] Content fingerprint: 64-bit simhash of extracted text in MCP / JSON / CSV / TEI / XML / frontmatter
- [x] Target-language filter: `--lang` ISO 639-1/639-3 rejects pages whose language does not match
- [x] Plain XML export (`--format xml`): Trafilatura-style `<doc>` with metadata and `<main>` paragraphs
- [x] Extraction presets: `--precision` / `--recall`, `--no-comments`, `--only-with-metadata` (CLI + MCP)
- [x] Competitive intelligence v2: brainstormed vs Firecrawl + Context7 (see Brainstorming v2 below)
- [x] `--topic` query-focused paragraph extraction (LLM-free; beats Firecrawl `highlights` 4 cr + Context7 `query-docs`)
- [x] `--summary` extractive summarization via TF-IDF + position scoring (LLM-free; beats Firecrawl `summary` 4 cr)
- [x] `--max-tokens` token-budget output (chars/4 approximation; cheaper than character `max_length`)
- [x] `peek` subcommand — return title + excerpt + key metadata only; skip body conversion
- [x] Recipe extractor (`--type recipe`) — JSON-LD Recipe → ingredient list + numbered steps + YAML frontmatter (prep/cook/servings)
- [x] FAQ extractor (`--type faq`) — JSON-LD FAQPage → Q+A as Markdown headings
- [x] Job posting extractor (`--type job`) — JSON-LD JobPosting → title/company/salary/date/apply
- [x] Event extractor (`--type event`) — JSON-LD Event → name/venue/start-end/ticket URL
- [x] Persistent file cache (`--cache-dir <path>`) — JSON files keyed by URL SHA-256; survives runs; better than in-memory TTL
- [x] Per-host token-bucket rate limiting (`--rate <req/s>`) — independent rate clock per host
- [x] `diff` subcommand — diff two URLs (or current vs cached file via `--cached-b`) at the Markdown line level
- [x] New shared modules: `transform.rs`, `structured.rs`, `persistent_cache.rs`, `diff_markdown.rs`, `branding.rs`
- [x] Direct deps: `sha2` (cache key hashing), `regex` (PII redaction, brand/design extraction)
- [x] `watch` subcommand (`src/main.rs::poll_once`): poll a URL on `--every` interval, emit a tab-separated line (timestamp, url, simhash, snippet) whenever the fingerprint changes; persists last-seen fingerprint under `--cache-dir` so restarts don't re-fire
- [x] `--webhook <url>` flag: POST `{event,url,format,result}` JSON to a webhook URL after each `fetch` completes (Firecrawl webhook parity for n8n/Make/Zapier integrations)
- [x] `branding` output format (`--format branding`, `src/branding.rs`): deterministic color/font/heading extraction from inline `<style>` blocks (≈ Firecrawl `branding` format, no LLM)
- [x] Competitive intelligence v3: brainstormed vs Firecrawl v2.11 (see Brainstorming v3 below)
- [x] `--format links` — all `<a href>` + text as JSON (Firecrawl `links` parity, free)
- [x] `--format images` — all `<img src>` + alt/title as JSON (Firecrawl `images` parity, free)
- [x] `--format product` — JSON-LD Product → structured JSON with variants/offers (Firecrawl `product` parity, deterministic, free)
- [x] `--include-selector` — keep only HTML elements matching CSS selectors before conversion (Firecrawl `includeTags` parity)
- [x] `--pii-redact` — regex redact emails, phone numbers, SSNs, credit cards from output (Firecrawl PII redaction, 4 cr → free)
- [x] `--mobile` flag — mobile User-Agent for responsive sites (Firecrawl `mobile: true` parity)
- [x] `map` subcommand — discover all URLs from HTML `<a href>` links (Firecrawl `/map` endpoint parity)
- [x] `search` subcommand — DuckDuckGo HTML web search, no API key, with `--fetch` to convert results to Markdown (Firecrawl `/search` parity, free)
- [x] `docs` subcommand — fetch README + metadata from crates.io, npm, or PyPI (poor-person's Context7, no API key, free)
- [x] `--proxy <url>` flag — route requests through HTTP/SOCKS proxy (Firecrawl proxy parity)
- [x] `--auth user:pass` flag — basic authentication for protected pages
- [x] New shared modules: `extract.rs` (links/images/product), `redact.rs` (PII redaction), `search.rs` (DDG web search), `docs.rs` (library doc fetcher)
- [x] `--proxy`/`--auth` extended to `peek` and `batch` commands (consistency — all HTTP-making commands now support proxy/auth)
- [x] Codebase audit: fixed regex-in-loop perf bug in `branding.rs` (OnceLock), collapsed dead if/else, resolved 96 clippy warnings → 0, added `--proxy`/`--auth` to `peek`/`batch`
- [x] Use `readabilityrs` for full Mozilla Readability.js compatibility (`--readability` opt-in on `fetch`, 93.8% test pass rate, free)
- [x] Local BM25 corpus index (`corpus index <dir>` / `corpus query <dir> <q>`) — query a directory of `.md` files offline, ≈ Context7 over any local corpus, no API key
- [x] Opt-in headless browser backend (`--features headless`, `--headless` flag on `fetch`, `--chrome-path <path>`) — routes requests through a real Chrome / Chromium for SPAs and `/interact` parity with Firecrawl
- [x] **Lean refactoring**: removed YouTube transcript, feed, JS interpreter modules; made `readability` an optional Cargo feature
- [x] **Streaming output**: `fetch` streams HTTP chunks (stderr progress) and emits Markdown blocks to stdout incrementally via `convert_progressive_with` (default for plain Markdown)
- [x] Background image extraction from CSS `background-image: url(...)` / `background: url(...)` (inline styles + `<style>` blocks) in `--format images`
- [x] `--no-cache` flag — bypass cache read/write for a single request (Firecrawl `ignoreCache` parity)
- [x] Table header promotion — first all-`<td>` row treated as GFM header (Firecrawl v2.11 table fix)
- [x] Escape angle brackets in Markdown link/image URLs (`<`/`>` → `%3C`/`%3E`)
- [x] `--sitemap-only` on `fetch --depth N` — crawl sitemap.xml URLs exclusively, no page-link following
- [x] `--cache-max-age SECONDS` — only reuse cache entries younger than N seconds
- [x] Word/character count fields on `PageMetadata` (`word_count` / `char_count`)
- [x] `--format attributes` + `--attr selector:attribute` — Firecrawl attributes parity
- [x] Richer `--format video` metadata (`title`, `thumbnail`, `duration`, JSON-LD VideoObject)
- [x] `--format menu` — JSON-LD Menu / MenuSection / MenuItem → structured JSON
- [x] Recursive sitemap index expansion (`Browser::expand_sitemap`)
- [x] `--format audio` — `<audio>` / embeds / JSON-LD AudioObject
- [x] MCP format parity for attributes / menu / video / audio / breadcrumbs
- [x] `--respect-robots` CLI opt-in for robots.txt
- [x] `--type howto` — JSON-LD HowTo → Markdown steps
- [x] `--format breadcrumbs` — JSON-LD BreadcrumbList as JSON
- [x] `--max-pages N` crawl cap
- [x] `--remove-base64-images` — strip `data:` image URIs from Markdown/HTML
- [x] `reading_time_minutes` on `PageMetadata` (≈ 200 wpm)
- [x] `--path-prefix` / `--path-exclude` crawl path filters
- [x] `--skip-tls-verify` — accept invalid TLS certs (corporate MITM)
- [x] `--format meta` — OG / Twitter / Dublin Core / standard meta JSON dump
- [x] `--cookie-file` — load Netscape or `name=value` cookie jar
- [x] `--exclude-tags` — strip named HTML tags (≈ Firecrawl `excludeTags`)
- [x] Stealth-ish default `Accept` / `Accept-Language` headers (overridable via `--header`)
- [x] `watch --diff` — unified Markdown diff on content change (persists body under `--cache-dir`)
- [x] `--include-tags` — keep only named HTML tags (merged with `--include-selector`)
- [x] `watch --webhook` — POST JSON change events on fingerprint change
- [x] `--format llms-txt` — single-page llms.txt-style title/description/links summary
- [x] Multi-page `--format llms-txt --depth` / `--sitemap-only` site index
- [x] `--wait-for-selector` for headless mode (≈ Firecrawl `waitFor`)
- [x] `--type qapage` / `--type speakable` JSON-LD extractors
- [x] Headless `--scroll` for lazy-load content
- [x] `--type course` / `--type software` JSON-LD extractors
- [x] `--format atom` (single-page + crawl/sitemap feed)
- [x] `--format rss` — RSS 2.0 feed alongside Atom (single-page + crawl/sitemap, writes `rss.xml`)
- [x] `--type organization` / `--type person` — JSON-LD entity cards (Organization + subtypes, Person)
- [x] `--wait-ms` headless CLI flag — expose existing `HeadlessOptions.wait_ms` (Firecrawl wait delay)
- [x] Crawl-mode fixture tests — mockito site + tempdir asserts over Atom/RSS/llms.txt aggregate surface (CI-safe)
- [x] `map --search QUERY` — case-insensitive URL/link-text filter (Firecrawl `/map?search=` parity)
- [x] Image dedup across `<img>` / inline `style` / `<style>` blocks — verified + regression tests (Trafilatura #946)
- [x] Inline-code escaping in link text — verified + regression test (Trafilatura 2.3.1 #954)
- [x] GitHub boilerplate: `hidden`-attribute strip, `flash` keyword, skip-link noise rule (#79)
- [x] `srcset` extraction in `--format images` — `<img srcset>` + `<picture><source srcset>` as own entries (#80)
- [x] `license` on `PageMetadata` — `rel="license"` link/anchor href, JSON + YAML frontmatter (#82)
- [x] MathML TeX annotation → `$$…$$` display math in Markdown conversion (#81)
- [x] `map --limit` + `map --sitemap` (Firecrawl `/map` parity) + sitemap-URL port bug fix (Sitemap/crawl/map shared)
- [x] CommonMark escaping fixes: `1.`/`123)` line-start markers escaped, `>` single-escaped (#85)
- [x] Lazy-loading image attrs in `--format images` — `data-src`/`data-lazy-src`/`data-original`/`data-lazy` + `data-srcset`/`data-lazy-srcset`, placeholder-src fallback (#86)
- [x] Definition lists: `<dl>/<dt>/<dd>` → `- **Term**: definition` bullets; orphan `<dd>` plain bullet (#87)
- [x] Code-block language hints: `lang-`, `highlight-source-`, `brush:`, `data-lang` variants (#88)
- [x] JSON body passthrough — single-JSON-document bodies emitted verbatim as ` ```json ` blocks (shape-detected via serde_json; fetch/batch/watch/MCP all covered) (#89)
- [x] Sitemap expansion budget — 100 child fetches / 50k URLs; exhaustion drains queued children (#90)
- [x] Bare `&` non-escaping regression test — html-to-markdown v2.5.0 parity (#91)
- [x] Parse.ly metadata fallbacks — `parsely-title`/`-author`/`-pub-date`/`-tags`/`-section` on all five chains; JSON-LD context handling verified no-gap (#92, #93)
- [x] Speed/footprint pass v24: tokio `rt-multi-thread` → `rt`+`sync` (`current_thread` runtime — crawl `JoinSet` tasks are I/O-only; no worker-pool startup per command)
- [x] `futures-util` slimmed to `default-features=false` + `std` (only `StreamExt` used); `cargo update` to latest semver-compatible deps
- [x] Release `panic = "abort"` — no `catch_unwind` anywhere; with LTO/strip the binary went 5.62 MB → 4.73 MB (-16%)
- [x] Regex hoists to `OnceLock`: `clean_markdown_noise` (11 patterns → one `NoiseRegexes` struct), `redact_pii` (4), `collect_inline_css` + `first_color_token` in branding.rs — removes 17 per-page regex compiles on batch/crawl paths
- [x] **v26 cycle — formal validation of the conversion contract** (`tests/property_convert.rs`): 16 universally-quantified properties over generated documents — independent oracle (a 40-line reference model of the conversion contract) + semantic invariants (noise containment, content fidelity, heading order, structure counts, option contracts) + algebraic laws (determinism, projection stability, absolutization idempotence) + parser cross-checks (CommonMark+GFM structure, emphasis spans)
- [x] **Bug: code blocks were corrupted** — `clean_markdown_noise` collapsed runs of spaces across the whole document, so code indentation (`    pass`) and inner spacing were destroyed, and code samples that looked like Wikipedia noise were rewritten. The noise cleanup is now fence-aware (`split_code_segments`)
- [x] **Bug: code indentation destroyed by whitespace trimming** — `PageToMarkdown::clean` trimmed *both* ends of every line; it now trims the end only
- [x] **Bug: `<hr>` after inline content became a heading** — `---` on the line after a paragraph is a setext underline, so the content silently turned into a heading; the rule now starts its own block
- [x] **Bug: content after `<blockquote>` was swallowed into the quote** — the `> ` prefix only covers the quote's own lines, so the next element became a lazy continuation; a blank line now ends the quote
- [x] **Bug: heading self-anchor links were never unwrapped** — the `heading_anchor` regex was anchored to the whole document (`^`/`$` without `(?m)`), but the pipeline always hands over text ending in a newline; the pattern is now line-anchored
- [x] **Bug: TEI/XML exports collapsed the page into one `<p>`** — the plain-text projection separated blocks with a single newline, so `tei_paragraphs` (blank-line split) found one paragraph; blocks are now separated by a blank line, matching the documented SPEC
- [x] **Bug: intraword emphasis was never rendered** — `called*branches*` is intraword emphasis, which CommonMark does not render; the emphasis markers now get a word boundary
- [x] Property restatement: the v25 diff properties claimed "one removed line ⇒ one removal"; joining lines is not the inverse of splitting them, so the precondition is now stated on the document's line count
- [x] MCP API contract tests: structured `format` returns `result` with an empty `markdown`, the response JSON carries the documented fields, and unsupported `format` / `attributes` without `attr` / `only_with_metadata` without metadata are request errors (SPEC contract, 5 new integration tests)

## In Progress

_None — v26 cycle complete._

### Scorecard — 2026-10, v16 cycle

| Dimension | Score | Evidence |
|-----------|-------|----------|
| Correctness & coverage | 4 | 428 tests green; fixture regression cases for converter/extractors; parse tests for CLI gating |
| Extraction fidelity | 4 | Extractors verified against live fixtures (org/person/rss end-to-end smokes) |
| Conversion quality | 4 | RSS/Atom feeds + entity cards render clean Markdown |
| CLI ergonomics | 4 | `--format rss` and `--wait-ms` gated/help-documented; SPEC synced |
| Maintainability | 4 | 0 clippy warnings; extractors follow `structured.rs` conventions |
| Docs alignment | 5 | README/SPEC/TODO/MEMORY updated in same change set |
| Footprint | 5 | No new dependencies; RSS emitter is std-only string building |
| Performance | 4 | Crawl-mode RSS reuses the metadata-only path (no conversion) |

Weakest: coverage of the streaming/crawl surface → next cycle, prefer fixture tests over live smokes. → ✅ Done (crawl fixture tests, #75)

### Scorecard — v17 cycle

| Dimension | Score | Evidence |
|-----------|-------|----------|
| Correctness & coverage | 5 | 436 tests; parity probes first, regression tests lock in verified behavior (dedup, inline-code, hidden-attr, flash, skip links) |
| Extraction fidelity | 4 | GitHub release pages now clean end-to-end; `srcset` gap found while probing #77 |
| Conversion quality | 4 | No regressions; noise rules extended deterministically |
| CLI ergonomics | 4 | `map --search` parity; help text stays lean |
| Maintainability | 4 | 0 clippy warnings; `filter_map_links` extracted as pure helper |
| Docs alignment | 5 | README/SPEC/TODO/MEMORY updated in the same change set |
| Footprint | 5 | No new dependencies |
| Performance | 4 | Unchanged; dedup shares one pass |

Weakest: image extraction completeness (`srcset`/`<picture>` sources missing) → #80. → ✅ Done (#80)

### Scorecard — v18 cycle

| Dimension | Score | Evidence |
|-----------|-------|----------|
| Correctness & coverage | 5 | 443 tests; fixture tests for srcset/picture, license link+anchor, TeX vs non-TeX annotation; live smokes green |
| Extraction fidelity | 5 | GitHub release pages clean end-to-end; `srcset`/`<picture>` closed the image-inventory gap |
| Conversion quality | 4 | `$$…$$` math added; no regressions in fixture outputs |
| CLI ergonomics | 4 | `license` in JSON + frontmatter; unchanged command surface |
| Maintainability | 4 | 0 clippy warnings; guarded match arm documented |
| Docs alignment | 5 | SPEC/README/TODO/MEMORY updated in the same change set |
| Footprint | 5 | No new dependencies |
| Performance | 4 | One extra linear `<source>` scan pass only |

Weakest: `map` subcommand lacks Firecrawl `/map` `limit`/`sitemap` params; CommonMark escaping edge cases unprobed → #83–#85.

### Brainstorming v19 — competitive intelligence (dogfooded research)

Researched via web2md itself: Firecrawl `/map` docs (limit, sitemap params confirmed). Jina docs unreachable this cycle (connection closed) — surface fully mined in v5.

| # | Feature | Beats | Status |
|---|---|---|---|
| 83 | `map --limit N` — cap discovered URLs | Firecrawl `/map?limit=` | ✅ Done |
| 84 | `map --sitemap` — merge sitemap.xml URLs with page-discovered links (deduped) | Firecrawl `/map` `sitemap="include"` | ✅ Done |
| 85 | CommonMark escaping quality pass — fixture-probe `1.` list starts, leading `-`/`>` in text, backslash-before-punctuation | Trafilatura 2.3.0 CommonMark escaping (#915/#924) | ✅ Done (ordered-list escape + `>` single-escape fixes) |

### Brainstorming v23 — Readability.js 0.5.0→0.6.0 diff (dogfooded research)

Researched via web2md itself: `mozilla/readability` compare 0.5.0...0.6.0 via the GitHub API (41 commits; tags carry no release notes). Crawl4AI/html-to-markdown mined in v22.

| # | Feature | Beats | Status |
|---|---|---|---|
| 92 | Parse.ly metadata — `parsely-title` / `parsely-author` / `parsely-pub-date` / `parsely-tags` / `parsely-section` as late fallbacks on all five metadata chains | Readability 0.6.0 #865 | ✅ Done |
| 93 | JSON-LD context robustness — probe `@type` arrays and `@context`-URL handling | Readability 0.6.0 #833/#940 (schema.org contexts), Trafilatura 2.4.0 #1035 | ✅ Verified no-gap (our matcher never compares `@context`; string + array `@type` already handled) |

**Skipped**: data-table-preserving div deletion (our stripping is keyword/semantic-tag based, not content-score deletion — no analogous behavior); `noscript` single-image copy (we deliberately skip JS-only fallbacks; lazy attrs now covered by #86); link-density API knob (internal); footnote negative-class removal (our keyword list never included `footnote`).

### Scorecard — v23 cycle

| Dimension | Score | Evidence |
|-----------|-------|----------|
| Correctness & coverage | 5 | 460 tests (+2): all five Parse.ly chains + priority/comma/repeat semantics |
| Extraction fidelity | 5 | Real-world CMS metadata (Parse.ly is on millions of publisher pages) now captured even without OG/Dublin Core |
| Conversion quality | 4 | Unchanged |
| CLI ergonomics | 4 | Unchanged — fallback-chain extensions surface through existing fields |
| Maintainability | 4 | 0 clippy warnings; one `collect_parsely_meta` helper reused five ways |
| Docs alignment | 5 | SPEC/MEMORY/TODO updated in the same change set |
| Footprint | 5 | No new dependencies |
| Performance | 4 | One extra meta scan per chain only when earlier sources miss |

Weakest: conversion quality untouched two cycles — v24 candidate: XML body passthrough (parked, no dogfooding hit yet); probing nested `<ol>`-in-`<li>` rendering (Readability #914 analog).

### Brainstorming v22 — new surfaces mined (Crawl4AI, html-to-markdown)

Researched via web2md itself: repos never mined before — `unclecode/crawl4ai` (v0.9.4–v0.9.6, latest 2026-11-20; security releases, details via its CHANGELOG.md) and `JohannesKaufmann/html-to-markdown` (v2.5.0–v2.5.2, latest 2026-06-07). Re-confirmed Firecrawl (still v2.11.0) and Jina (no releases) — mined in prior cycles.

| # | Feature | Beats | Status |
|---|---|---|---|
| 90 | Sitemap expansion budget — max 100 child-sitemap fetches / 50k page URLs in `expand_sitemap` (`_with_caps` seam); exhaustion drains already-fetched children instead of discarding them | Crawl4AI 0.9.6 unbounded-sitemap-seeder hardening | ✅ Done |
| 91 | Bare `&` non-escaping — probe confirmed we already match html-to-markdown v2.5.0 ("don't escape & anymore"); deliverable is the regression test | html-to-markdown v2.5.0 | ✅ Verified no-op + regression test |

**Skipped**: Crawl4AI SSRF/browser-context advisories (multi-tenant-server threat model — web2md is a local CLI); html-to-markdown table cell-padding option (we auto-trim cells); "link no longer falls back to title" (our `link_label` fallback chain is deliberate and richer).

### Scorecard — v22 cycle

| Dimension | Score | Evidence |
|-----------|-------|----------|
| Correctness & coverage | 5 | 458 tests (+3); budget tests mockito-backed incl. the drain-not-discard behavior |
| Extraction fidelity | 4 | Unchanged — robustness cycle, not extraction |
| Conversion quality | 4 | Unchanged; `&` behavior locked in by test |
| CLI ergonomics | 4 | Unchanged — caps are fixed constants, no new flags |
| Maintainability | 4 | 0 clippy warnings; `_with_caps` seam keeps caps testable without 100 mock routes |
| Docs alignment | 5 | SPEC/MEMORY/TODO updated in the same change set |
| Footprint | 5 | No new dependencies |
| Performance | 4 | Budget only caps pathological sitemap indexes; normal paths unchanged |

Weakest: extraction/conversion unchanged this cycle — v23 candidates: XML body passthrough if a dogfooding hit occurs; Readability.js 0.6.0 diff (no release notes available via tags).

### Brainstorming v21 — audit-driven (research found no new competitor surface)

Researched via web2md itself: Firecrawl releases (`fetch api.github.com/...releases`) — latest still v2.11.0, fully mined in v3/v5; Jina Reader releases `[]` (none ever, commits end 2026-05). No new deterministic gaps on any competitor surface.

Cycle instead driven by a dogfooding bug found while researching: fetching JSON API endpoints through the default pipeline emitted mangled, unparseable JSON (escape sequences decoded, markdown escaping applied).

| # | Feature | Beats | Status |
|---|---|---|---|
| 89 | JSON body passthrough — body parsing as a single JSON document (serde_json check, cache-proof shape detection) emitted verbatim as a ` ```json ` fenced block; covers `fetch`/`batch`/`watch`/`MCP` via both conversion entry points | Firecrawl/Jina content-type detection | ✅ Done |

**Skipped**: XML/RSS passthrough (feeds better served by `--format atom`/`rss`; sitemap XML has dedicated paths) — revisit if dogfooding hits it.

Housekeeping: removed pre-existing duplicated `#[test]` attribute in `html_to_md.rs` tests.

### Scorecard — v21 cycle

| Dimension | Score | Evidence |
|-----------|-------|----------|
| Correctness & coverage | 5 | 455 tests (+5: JSON verbatim, array body, malformed JSON, JSONL, progressive path, JSON-LD regression) |
| Extraction fidelity | 5 | API endpoints round-trip end-to-end (verified: GitHub commits JSON now parses cleanly after conversion) |
| Conversion quality | 4 | No HTML-path regressions; JSON emitted verbatim without escaping artifacts |
| CLI ergonomics | 4 | Zero-flag fix — no new surface to document |
| Maintainability | 4 | 0 clippy warnings; one shared guard helper, two call sites |
| Docs alignment | 5 | SPEC/MEMORY/TODO updated in the same change set |
| Footprint | 5 | No new dependencies (serde_json already present) |
| Performance | 4 | One trim+parse check only on non-`{`/`[` bodies; JSON pages skip the full conversion pipeline (faster) |

Weakest: conversion quality unchanged — v20's candidate for XML passthrough stays parked pending a real dogfooding hit.

### Brainstorming v20 — competitive intelligence (dogfooded research)

Researched via web2md itself: Trafilatura 2.4.0 release notes via GitHub API (`fetch https://api.github.com/repos/adbar/trafilatura/releases?per_page=5`). Firecrawl and Jina surfaces fully mined in v3–v5 — no new deterministic gaps. Netscape cookie file (#1156) was already done in v12 (`--cookie-file`).

| # | Feature | Beats | Status |
|---|---|---|---|
| 86 | Lazy-loading image attrs in `--format images` (`data-src`, `data-lazy-src`, `data-original`, `data-lazy`, `data-srcset`, `data-lazy-srcset`, `<source data-srcset>`) | Trafilatura 2.4.0 #1169/#1179 | ✅ Done |
| 87 | Definition lists: `<dl>/<dt>/<dd>` → `- **Term**: definition` bullets | Trafilatura 2.4.0 output formats (#975/#978) | ✅ Done |
| 88 | Code-block language hints beyond `language-`: `lang-`, `highlight-source-`, `brush:`, `data-lang` | Trafilatura 2.4.0 #1083 | ✅ Done |

**Skipped**: sitemaps-from-caller-text (#983 — no local-file sitemap input in CLI surface); progress bar / URL-derived output names (#976 — UX polish, low value vs current stderr progress); crawl meta-refresh resume (#1046 — meta refresh redirects already handled by redirect following in `browser/`).

### Scorecard — v20 cycle

| Dimension | Score | Evidence |
|-----------|-------|----------|
| Correctness & coverage | 5 | 450 tests (up from 445); fixture tests for lazy attrs, `<dl>` rendering, all four language-hint variants |
| Extraction fidelity | 5 | Lazy-loaded galleries now inventory completely; placeholder-src fallback verified |
| Conversion quality | 5 | `<dl>` renders as renderer-proof bullets; language hints on code blocks across highlighter ecosystems |
| CLI ergonomics | 4 | Unchanged — all three features are refinements of existing flags |
| Maintainability | 4 | 0 clippy warnings; single `extract_language_class` funnel; additive match arms only |
| Docs alignment | 5 | SPEC/MEMORY/TODO updated in the same change set |
| Footprint | 5 | No new dependencies |
| Performance | 4 | One extra attr-probe per `<img>`/`<code>` tag only |

Weakest: CLI ergonomics untouched this cycle — no change needed; candidates for v21 tracked in Brainstorming.

### Brainstorming v18 — competitive intelligence (dogfooded research)

Researched via web2md itself: Trafilatura 2.3.0 release notes (GitHub). Firecrawl v2.11 and Jina fully mined in v3/v5.

| # | Feature | Beats | Status |
|---|---|---|---|
| 80 | `srcset` extraction in `--format images` (`<img srcset>` + `<picture><source srcset>`) | Trafilatura #904 image-preservation spirit; Jina full-asset inventory | ✅ Done |
| 81 | LaTeX math in Markdown — `<annotation encoding="application/x-tex">` → `$$…$$` | Trafilatura 2.3.0 LaTeX math | ✅ Done |
| 82 | License metadata — `rel="license"` links on `PageMetadata` | Trafilatura 2.3.0 license links | ✅ Done |

**Skipped**: forms/infinite-scroll extraction (browser/UX semantics, not Markdown content); link-farm rework (already covered by link-heavy boilerplate stripping).

### Brainstorming v17 — competitive intelligence (dogfooded research)

Researched via web2md itself: Trafilatura 2.3.1 releases (GitHub), Firecrawl v2.11 (already mined in v3), Jina reader (no releases).

| # | Feature | Beats | Status |
|---|---|---|---|
| 75 | Crawl-mode fixture tests (Atom/RSS/llms.txt aggregate surface, mockito + tempdir) | CI-safe coverage of our own weakest scorecard dimension | ✅ Done |
| 76 | `map --search QUERY` — filter discovered URLs by keyword/substring | Firecrawl `/map?search=` | ✅ Done |
| 77 | Image dedup — same `src` emitted once across `<img>` + CSS background sources | Trafilatura 2.3 #946 (repeat image paragraphs) | ✅ Verified (dedup already correct) + regression tests |
| 78 | Inline-code escaping precision — Markdown chars inside `<code>` in link text left unescaped | Trafilatura 2.3.1 #954 | ✅ Verified (already correct) + regression test |
| 79 | GitHub-style boilerplate keywords (skip-to-content, dismiss-alert chrome leaked on release pages) | Extraction fidelity on JS-heavy portals | ✅ Done (`hidden`-attr rule + `flash` keyword + skip-link regex) |

**Skipped**: Jina has no GitHub releases to mine; Firecrawl v2.11 gaps fully mined in v3.

## Brainstorming

_Competitive gaps vs Trafilatura, Firecrawl, Readability.js, and rs-trafilatura:_

- PDF output format for archival pipelines — plain text done via `--format text`; PDF remains future work
- `--include-links` element toggle (Trafilatura parity) — `--no-tables` and `--no-links` already implemented
- Word/character count fields on `PageMetadata` — ✅ Done (`word_count` / `char_count` via content signals)

### Brainstorming v2 — beating Firecrawl and Context7

**Our strategic advantages** (local-first, no API key, no SaaS, in-house extraction, free forever):

1. **No LLM dependency** — every feature below is deterministic from JSON-LD, microdata, or local statistics. Cheaper, faster, deterministic, private.
2. **No API key / no rate limit** — usable offline, in CI, in air-gapped environments. (`--proxy` available for corporate networks.)
3. **Context7-equivalent token shaping for any page** — Firecrawl just hands back the page; we can shape output by query, budget, or topic.
4. **Domain-specific extractors** that Firecrawl doesn't ship as turnkey formats (Recipe, FAQPage, JobPosting, Event — all JSON-LD).

**What Firecrawl has that we don't**: browser automation (`actions`/`interact`), screenshots, audio/video extraction, PDF/DOCX parsing.

**What Context7 has that we don't**: pre-curated library index, automatic version detection, library-aware retrieval. (We now have `docs` subcommand for live README fetching from any registry.)

**Prioritized backlog** (see Pending for items being implemented this cycle):

| # | Feature | Beats | Status |
|---|---|---|---|
| 1 | `--topic` query-focused paragraph extraction | Firecrawl `highlights`, Context7 `query-docs` | ✅ Done |
| 2 | `--summary` extractive summarization (LLM-free TF scoring) | Firecrawl `summary` (LLM, 4 cr) | ✅ Done |
| 3 | `--max-tokens` token-budget output | Firecrawl `maxAge`/`max_length`, Context7 token shaping | ✅ Done |
| 4 | `peek` subcommand — metadata + excerpt only | Firecrawl none — saves full fetch cost | ✅ Done |
| 5 | Recipe extractor (`--type recipe`, JSON-LD Recipe) | Firecrawl `json` schema (4 cr) | ✅ Done |
| 6 | FAQ extractor (`--type faq`, JSON-LD FAQPage) | Firecrawl `json` schema (4 cr) | ✅ Done |
| 7 | Job posting extractor (`--type job`, JSON-LD JobPosting) | Firecrawl none specifically | ✅ Done |
| 8 | Event extractor (`--type event`, JSON-LD Event) | Firecrawl none specifically | ✅ Done |
| 9 | Persistent file cache (`--cache-dir`) survives runs | Firecrawl cloud cache (paid) | ✅ Done |
| 10 | Per-host token-bucket rate limiting (`--rate`) | Firecrawl flat 60s/page + paid enhanced proxy | ✅ Done |
| 11 | `diff` subcommand — URL vs URL or vs cached | Firecrawl `changeTracking` (paywalled) | ✅ Done |
| 13 | `watch` subcommand — poll URL, emit on simhash change | Firecrawl `changeTracking` (polling) | ✅ Done |
| 14 | `--webhook <url>` delivery (n8n/Make/Zapier) | Firecrawl webhooks (paid tier) | ✅ Done |
| 15 | `branding` output format (top-N CSS colors + fonts) | Firecrawl `branding` (paid format) | ✅ Done |

### Brainstorming v3 — surpassing Firecrawl v2.11

**Firecrawl's current edge** (from docs.firecrawl.dev, v2.11):
- `links` format — all links as JSON
- `images` format — all images as JSON
- `product` format — deterministic structured product (title, price, variants)
- `includeTags` / `excludeTags` — CSS selector content filtering
- `mobile: true` — mobile device emulation
- PII redaction — 4 credits/page, regex-based
- `/map` endpoint — discover all URLs on a site
- `/search` — web search (paid proxy)
- `/interact` — browser automation (paid)
- `screenshot` — page screenshots (paid)
- PDF/DOCX parsing (paid, 1 cr/page)

**Our strategy**: implement every deterministic Firecrawl feature locally, free, offline. Skip only features that fundamentally require a SaaS proxy or headless browser.

**Prioritized backlog v3**:

| # | Feature | Beats | Status |
|---|---|---|---|
| 16 | `--format links` — all `<a href>` + text as JSON | Firecrawl `links` format | ✅ Done |
| 17 | `--format images` — all `<img>` + alt as JSON | Firecrawl `images` format | ✅ Done |
| 18 | `--format product` — JSON-LD Product → structured JSON | Firecrawl `product` (deterministic, free) | ✅ Done |
| 19 | `--include-selector` — keep only matching elements | Firecrawl `includeTags` | ✅ Done |
| 20 | `--pii-redact` — regex redact emails/phones/SSN/cards | Firecrawl PII redaction (4 cr → free) | ✅ Done |
| 21 | `--mobile` flag — mobile User-Agent | Firecrawl `mobile: true` | ✅ Done |
| 22 | `map` subcommand — discover all URLs from HTML | Firecrawl `/map` endpoint | ✅ Done |
| 23 | `search` subcommand — DDG HTML web search, no API key | Firecrawl `/search` (paid proxy) | ✅ Done |
| 24 | `docs` subcommand — fetch README from any registry | Context7 (curated index) | ✅ Done |
| 25 | `--proxy` flag — HTTP/SOCKS proxy support | Firecrawl proxy support | ✅ Done |
| 26 | `--auth` flag — basic authentication | Firecrawl auth header | ✅ Done |

**Later** (lower leverage, requires external services or large effort):
- Web search — ✅ Done (DuckDuckGo HTML, `search` subcommand)
- Headless browser backend — ✅ Done (`--features headless` + `--headless` on `fetch`)
- PDF/DOCX parsing from URLs (`lopdf`, `docx-rs`) — keep out unless demand warrants the binary-size cost
- Local-web search backend: index CLI docs and serve them via Context7-compatible endpoints
- Library doc fetcher — ✅ Done (`docs` subcommand, crates.io/npm/PyPI)
- Readability.js extraction — ✅ Done (`readabilityrs` + `--readability` flag on `fetch`)
- `--no-tables` / `--no-links` explicit element toggles for Trafilatura parity — ✅ Already implemented
- Local BM25 corpus index — ✅ Done (`corpus` subcommand)

### Brainstorming v4 — beating Firecrawl on the remaining hard surface

With v3 closing every deterministic Firecrawl gap we can ship without a headless
browser, the remaining frontier is the browser-driven surface. v4 makes those
optional + local:

- `--readability` on `fetch` (Mozilla Readability.js via `readabilityrs`) — drops in the same 93.8% test pass rate as Firefox Reader View for any URL.
- `corpus` subcommand (BM25 over `.md` files) — `corpus index <dir>` to persist `.web2md-index.json`, `corpus query <dir> <q>` for ranked hits with snippets. Replaces paid "ask a corpus" APIs over a directory of `web2md batch --output` outputs.
- `--features headless` + `--headless` on `fetch` — opt-in `headless_chrome` backend for JS-heavy SPAs. Adds Chromium to the binary's required-runtime set when the feature is enabled.

| # | Feature | Beats | Status |
|---|---|---|---|
| 27 | `--readability` Mozilla Readability.js extraction | Firecrawl default extraction on article URLs | ✅ Done |
| 28 | `corpus index` / `corpus query` over local `.md` directory | Context7 / paid "corpus Q&A" | ✅ Done |
| 29 | `--features headless` + `--headless` for true SPA render | Firecrawl `/interact` (paid) | ✅ Done |

### Brainstorming v5 — competitive intelligence (Aug 2026)

Researched Firecrawl v2.9–v2.11, Jina Reader (2026-04), and Trafilatura v2.2.

**New gaps identified (deterministic, no LLM, no SaaS — all feasible locally):**

| # | Feature | Beats | Status |
|---|---|---|---|
| 30 | `--links-summary` — append deduplicated link list at end of Markdown | Jina `X-With-Links-Summary` | ✅ Done |
| 31 | `--images-summary` — append deduplicated image list at end of Markdown | Jina `X-With-Images-Summary` | ✅ Done |
| 32 | `--format video` — extract `<video>`, `<source>`, embedded video URLs as JSON | Firecrawl `video` format (paid) | ✅ Done |
| 33 | `--include-domains` / `--exclude-domains` on `search` | Firecrawl `/search` domain filters | ✅ Done |
| 34 | `--chunk` — split Markdown by headings for RAG pipelines | Jina `X-Markdown-Chunking` | ✅ Done |
| 35 | `<sup>`/`<sub>` tag handling in HTML-to-Markdown | Trafilatura v2.2 sup/sub support | ✅ Done |

**Skipped (requires LLM, SaaS, or heavy deps — violates our constraint):**
- Firecrawl `query`/`question` format (LLM)
- Firecrawl `deterministicJson` (SaaS extractor caching)
- Firecrawl `/interact` browser automation (SaaS infrastructure)
- Firecrawl `/parse` endpoint (requires PDF/DOCX parsers — deferred)
- Firecrawl Research Index (SaaS, arXiv corpus)
- Jina `X-With-Generated-Alt` (VLM for alt text)
- Jina PDF/Office uploads (requires file format parsers)

### Brainstorming v6 — competitive intelligence (Aug 2026, round 2)

Researched Firecrawl v2.11.0 release notes, Jina Reader 2026-04 OSS sync, and Trafilatura v2.2.0.

**New gaps identified (deterministic, no LLM, no SaaS — all feasible locally):**

| # | Feature | Beats | Status |
|---|---|---|---|
| 36 | Background image extraction from CSS `background-image: url(...)` — include in `--format images` output | Firecrawl v2.11 background image extraction | ✅ Done |
| 37 | `--no-cache` flag on `fetch` — bypass cache for a single request | Firecrawl `ignoreCache` parameter | ✅ Done |
| 38 | Table header promotion — first row with `td` cells promoted to header row | Firecrawl v2.11 table fix | ✅ Done |
| 39 | Escape angle brackets in Markdown link URLs | Trafilatura v2.2 (#877) | ✅ Done |
| 40 | `crawl --sitemap-only` — use sitemap URLs exclusively, don't follow page links | Firecrawl sitemap-only crawl mode | ✅ Done |
| 41 | `--cache-max-age SECONDS` — only use cache if younger than N seconds | Firecrawl `minAge` parameter | ✅ Done |

**Skipped (requires LLM, SaaS, or heavy deps — violates our constraint):**
- Firecrawl `/agent` queries (LLM-powered, Spark model family)
- Firecrawl `/monitor` web-scale always-on search (SaaS infrastructure)
- Firecrawl Research Index (SaaS, arXiv corpus)
- Firecrawl `question` format (LLM)
- Firecrawl `highlights` format (LLM-backed relevance model)
- Firecrawl `lockdown` mode (SaaS index serving)
- Firecrawl `/parse` endpoint (requires PDF/DOCX parsers — deferred)
- Jina ReaderLM-v2 model (1.5B parameter LLM)
- Jina VLM image captioning (`x-with-generated-alt`)

### Brainstorming v7 — next cycle candidates

Deterministic gaps still open after v6 (no LLM / no SaaS):

| # | Feature | Beats | Status |
|---|---|---|---|
| 42 | Word/character count fields on `PageMetadata` | Trafilatura metadata parity | ✅ Done |
| 43 | `--format attributes` — extract named HTML attributes as JSON | Firecrawl `attributes` format | ✅ Done |
| 44 | Richer `--format video` metadata (title, thumbnail, duration when present) | Firecrawl v2.11 `document.videos[]` | ✅ Done |
| 45 | `--format menu` — JSON-LD Menu / MenuSection / MenuItem as structured JSON | Firecrawl `menu` format | ✅ Done |

**Still deferred** (heavy deps or SaaS): PDF/DOCX parsing, screenshots, LLM question/highlights, Research Index.

### Brainstorming v8 — next cycle candidates

| # | Feature | Beats | Status |
|---|---|---|---|
| 46 | Expand sitemap indexes recursively in `--sitemap-only` / `sitemap` | Firecrawl multi-sitemap crawl | ✅ Done |
| 47 | `--format audio` — `<audio>` / `<source>` / known audio embeds as JSON | Firecrawl `audio` format | ✅ Done |
| 48 | MCP tool parity for `attributes` / `menu` / `video` formats | Firecrawl MCP surface | ✅ Done |
| 49 | Markdown output quality pass: code-block language injection fix, class/id boilerplate stripping, Wikipedia citation/edit-link/File-link cleanup, heading anchor unwrapping | Firecrawl `onlyCleanContent` (deterministic portion) | ✅ Done |

### Brainstorming v9 — Aug/Oct 2026

| # | Feature | Beats | Status |
|---|---|---|---|
| 50 | `--respect-robots` CLI opt-in | Trafilatura / polite crawlers | ✅ Done |
| 51 | `--type howto` JSON-LD HowTo → Markdown | Firecrawl `json` schema (4 cr) | ✅ Done |
| 52 | `--format breadcrumbs` JSON-LD BreadcrumbList | Firecrawl schema extract | ✅ Done |
| 53 | `--max-pages N` crawl page cap | Firecrawl crawl `limit` | ✅ Done |

### Brainstorming v10 — next cycle candidates

| # | Feature | Beats | Status |
|---|---|---|---|
| 54 | `--remove-base64-images` strip `data:` image URIs from Markdown | Firecrawl `removeBase64Images` | ✅ Done |
| 55 | Reading-time estimate on `PageMetadata` | Trafilatura metadata parity | ✅ Done |
| 56 | `--path-prefix` / `--path-exclude` crawl path filters | Firecrawl crawl path filters | ✅ Done |

### Brainstorming v11 — next cycle candidates

| # | Feature | Beats | Status |
|---|---|---|---|
| 57 | `--skip-tls-verify` for corporate MITM proxies | Firecrawl `skipTlsVerification` | ✅ Done |
| 58 | `--format meta` — dump OG/Twitter/Dublin Core as JSON | Firecrawl metadata-only scrape | ✅ Done |
| 59 | Cookie jar file load (`--cookie-file`) | Session reuse without retyping | ✅ Done |

**Still deferred**: PDF/DOCX (`--format pdf` / `/parse`), screenshots, LLM formats.

### Brainstorming v12 — next cycle candidates

| # | Feature | Beats | Status |
|---|---|---|---|
| 60 | `--format change-tracking` / HTML diff annotations for watch | Trafilatura change detection UX | ✅ Done (`watch --diff`) |
| 61 | Stealth-ish default headers (Accept-Language, Sec-CH-UA lite) | Firecrawl anti-bot headers | ✅ Done |
| 62 | `--exclude-tags` alias list for common boilerplate tags | Firecrawl `excludeTags` | ✅ Done |

### Brainstorming v13 — next cycle candidates

| # | Feature | Beats | Status |
|---|---|---|---|
| 63 | `--include-tags` keep only named tags (inverse of exclude-tags) | Firecrawl `includeTags` tag mode | ✅ Done |
| 64 | Persist watch webhook on change (`watch --webhook`) | Firecrawl crawl webhook parity | ✅ Done |
| 65 | `--format llms-txt` site summary for AI crawlers | llms.txt / Context7-style docs index | ✅ Done |

### Brainstorming v14 — next cycle candidates

| # | Feature | Beats | Status |
|---|---|---|---|
| 66 | Multi-page `llms-txt` from sitemap / crawl | Full-site llms.txt generators | ✅ Done |
| 67 | `--wait-for-selector` for headless mode | Firecrawl waitFor | ✅ Done |
| 68 | JSON-LD `QAPage` / `Speakable` extractors | Schema.org long-tail | ✅ Done |

### Brainstorming v15 — next cycle candidates

| # | Feature | Beats | Status |
|---|---|---|---|
| 69 | `--scroll` / lazy-load wait in headless | Firecrawl scroll actions | ✅ Done |
| 70 | JSON-LD `Course` / `SoftwareApplication` extractors | Schema.org long-tail | ✅ Done |
| 71 | `--format atom` / RSS feed emit from crawl | Trafilatura feed export | ✅ Done (`--format atom`) |

### Brainstorming v16 — next cycle candidates

| # | Feature | Beats | Status |
|---|---|---|---|
| 72 | `--format rss` (RSS 2.0) alongside Atom | Trafilatura feed export | ✅ Done |
| 73 | JSON-LD `Organization` / `Person` profile extractors | Schema.org entity cards | ✅ Done |
| 74 | Headless `--wait-ms` CLI flag (expose existing HeadlessOptions.wait_ms) | Firecrawl wait delay | ✅ Done |
### Scorecard — v24 cycle (speed & footprint pass)

| Dimension | Score | Evidence |
|-----------|-------|----------|
| Correctness & coverage | 5 | 460 tests green (384 lib + 35 bin + 41 integration) |
| Extraction fidelity | 4 | Unchanged — no converter edits |
| Conversion quality | 4 | Unchanged |
| CLI ergonomics | 4 | Unchanged — zero flag surface delta |
| Maintainability | 4 | 0 clippy warnings; `NoiseRegexes`/`PiiRegexes` OnceLock structs match existing `RE_MD`/`RE_HTML` conventions |
| Docs alignment | 5 | ARCHITECTURE (runtime flavor, binary size) / TODO / MEMORY updated |
| Footprint | 5 | 5.62 → 4.73 MB (-16%); `rt-multi-thread` and futures proc-macro chain dropped |
| Performance | 4 | No per-run worker-pool spawn; 17 regex compiles removed per converted page on batch/crawl paths |

Weakest: conversion inner loop (per-node string work in `html_to_md.rs`) unprofiled — next cycle candidate: criterion-free micro-bench or a large-fixture timing test before touching the mature module.

### Brainstorming v17 — property-based (formal) testing

| # | Feature | Beats | Status |
|---|---|---|---|
| 75 | Property-based test suite (`proptest`, dev-dep) | — | ✅ Done — `tests/property.rs` 36 quantified invariants + `src/tui.rs` inline `mod props`; found & fixed 3 real bugs |
| 76 | Char-boundary walk-back fix in `mcp.rs::truncate_with_marker` | — | ✅ Done — `&text[..max]` panicked mid-UTF-8 on `--max-length` with any non-ASCII page (CLI + MCP) |
| 77 | Diff body-line miscount in `diff_markdown.rs::summarize` | — | ✅ Done — diff hunks whose content starts with `+`/`--` were skipped (conservation broke) |
| 78 | Wrap-around hole in `tui.rs::find_match_backward` | — | ✅ Done — `from` index itself never searched; backward search missed the cursor's own match (forward included it) |
| 79 | Char-boundary walk-back in `transform.rs::truncate_with_marker` | — | ✅ Done — second while-loop decremented `cut` without re-snapping; `s[..cut]` panicked mid-char |

### Scorecard — v25 cycle (formal methods / property testing)

| Dimension | Score | Evidence |
|-----------|-------|----------|
| Correctness & coverage | 5 | 499 tests green (384 lib + 38 bin + 41 integration + 36 property); 3 panic/logic bugs found and fixed by generated cases |
| Extraction fidelity | 4 | Unchanged — fixes only in truncation/diff/TUI helpers |
| Conversion quality | 4 | Unchanged |
| CLI ergonomics | 4 | Unchanged |
| Maintainability | 4 | 0 clippy warnings; proptest is dev-dep only (no runtime weight); regression seeds persisted (`tests/property.proptest-regressions`, `proptest-regressions/tui.txt`) |
| Docs alignment | 5 | TODO / MEMORY updated |
| Footprint | 5 | No production-dep change — binary stays 4.73 MB |
| Performance | 4 | Unchanged |

Weakest: extraction fidelity & conversion quality — proptest now guards the *helpers*; next cycle could extend generated HTML strategies to assert semantic invariants on `PageToMarkdown::convert` output (idempotence of `strip_markdown`, heading-order preservation).

### Brainstorming v26 — formal methods over the conversion contract

v25 guarded the *helpers* with properties; v26 states the **conversion pipeline** contract as universally-quantified invariants over generated documents (`tests/property_convert.rs`, 16 properties):

| # | Statement | Kind | Status |
|---|---|---|---|
| 94 | Independent oracle — a 40-line reference model of the conversion contract (setext/ATX headings, list markers, link syntax, emphasis, code fences, GFM tables, boilerplate removal) compared line-for-line with the implementation | oracle | ✅ Done |
| 95 | Semantic invariants — noise containment, content fidelity, heading order/level, table & list counts, option contracts (`include_images` / `include_links` / `include_tables` / `keep_header`) | invariant | ✅ Done |
| 96 | Structural validity — balanced code fences, two independent heading detectors agree, every `<` escaped, no trailing whitespace | invariant | ✅ Done |
| 97 | Parser cross-check — a real CommonMark+GFM parser sees the same headings/tables/code blocks/list items/emphasis spans as the source HTML | cross-check | ✅ Done |
| 98 | Algebraic laws — determinism, plain-text projection stability, link absolutization idempotence | law | ✅ Done |
| 99 | Export contract — TEI/XML emit one `<p>` per paragraph (the documented SPEC promise) | invariant | ✅ Done |

**7 real defects found and fixed** (none were caught by the 499 hand-written tests): code blocks corrupted by the noise cleanup, code indentation destroyed by line trimming, `<hr>`/`<blockquote>`/table block separation, heading self-anchors never unwrapped, TEI/XML collapsing the page into one `<p>`, and intraword emphasis never rendered.

### Scorecard — v26 cycle (formal methods / conversion contract)

| Dimension | Score | Evidence |
|-----------|-------|----------|
| Correctness & coverage | 5 | 529 tests green (393 lib + 38 bin + 46 integration + 36 property + 16 conversion-property); 7 pipeline defects found by generated cases |
| Extraction fidelity | 5 | Code blocks verbatim (indentation, spacing, noise-looking samples); intraword emphasis renders; paragraph structure survives into plain text / TEI / XML |
| Conversion quality | 5 | Block boundaries are CommonMark-correct (rule, quote, table, code fence each start their own block); no accidental setext headings |
| CLI ergonomics | 4 | Unchanged — zero flag surface delta; the fixes are output-side only |
| Maintainability | 4 | 0 clippy warnings; noise cleanup split into fence-aware segments; `NoiseRegexes` hoisted to module scope |
| Docs alignment | 5 | TODO / MEMORY / SPEC / AGENTS updated in the same change set |
| Footprint | 5 | No production-dep change; proptest stays a dev-dep (pulldown-cmark was already a production dep and is reused as the parser oracle) |
| Performance | 4 | One extra line scan per page (fence segmentation) — negligible; the noise regexes still compile once per process |

Weakest: the properties cover the *Markdown* surface; the structured extractors (`extract_links`, `extract_images`, `extract_product`, …) are only guarded by totality — next cycle candidate: property-based contracts for the structured-output JSON shapes (field presence, dedup, absolutization) and for the crawl/BFS scope rules.
