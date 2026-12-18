use std::ops::Range;

use pulldown_cmark::{
    Alignment, BlockQuoteKind, CodeBlockKind, Event, HeadingLevel, Options, Parser, Tag, TagEnd,
};

use crate::frontmatter::parse_frontmatter;
use crate::ir::{
    AlertKind, BlockKind, BlockNode, CarouselSlide, ColumnAlign, DocumentIr, FootnoteDef,
    InlineNode, ListItem, TocItem, plain_text, stable_block_id,
};
use crate::math::{is_valid_inline_math, try_extract_bracket_math_block};
use crate::slug::Slugger;

/// Parses a complete Markdown document into a [`DocumentIr`] preserving UTF-8 byte spans.
pub fn parse_document(source: &str) -> DocumentIr {
    let (frontmatter, body_offset) = parse_frontmatter(source);
    let body = &source[body_offset..];

    let mut slugger = Slugger::new();
    let mut toc = Vec::new();
    let mut footnotes = Vec::new();

    let blocks = parse_fragment(
        body,
        body_offset,
        &mut slugger,
        Some(&mut toc),
        Some(&mut footnotes),
    );

    let mut anchors = Vec::new();
    for (idx, block) in blocks.iter().enumerate() {
        if let BlockKind::Heading { slug, .. } = &block.kind {
            anchors.push((slug.clone(), idx));
        }
    }

    DocumentIr {
        frontmatter,
        blocks,
        toc,
        anchors,
        footnotes,
    }
}

/// Finds the top-level block containing `byte_offset` in `O(log N)` time,
/// returning `(block_index, progress_ratio_0_to_1)` for Split Mode scroll sync (`TECH-02` 5.1).
pub fn find_block_for_byte(blocks: &[BlockNode], byte_offset: usize) -> Option<(usize, f32)> {
    if blocks.is_empty() {
        return None;
    }
    let idx = blocks
        .partition_point(|b| b.source_span.start <= byte_offset)
        .saturating_sub(1);
    let span = &blocks[idx].source_span;
    let len = span.end.saturating_sub(span.start);
    let ratio = if len == 0 {
        0.0
    } else {
        ((byte_offset.saturating_sub(span.start)) as f32 / len as f32).clamp(0.0, 1.0)
    };
    Some((idx, ratio))
}

fn parser_options() -> Options {
    Options::ENABLE_TABLES
        | Options::ENABLE_FOOTNOTES
        | Options::ENABLE_STRIKETHROUGH
        | Options::ENABLE_TASKLISTS
        | Options::ENABLE_MATH
        | Options::ENABLE_GFM
}

fn parse_fragment(
    body: &str,
    base_offset: usize,
    slugger: &mut Slugger,
    toc: Option<&mut Vec<TocItem>>,
    footnotes: Option<&mut Vec<FootnoteDef>>,
) -> Vec<BlockNode> {
    let events: Vec<(Event<'_>, Range<usize>)> = Parser::new_ext(body, parser_options())
        .into_offset_iter()
        .collect();
    let mut ctx = ParseCtx {
        body,
        base_offset,
        events: &events,
        pos: 0,
        slugger,
        toc,
        footnotes,
        ordinal: 0,
    };
    ctx.parse_blocks_until(None)
}

struct ParseCtx<'a, 'b> {
    body: &'a str,
    base_offset: usize,
    events: &'b [(Event<'a>, Range<usize>)],
    pos: usize,
    slugger: &'b mut Slugger,
    toc: Option<&'b mut Vec<TocItem>>,
    footnotes: Option<&'b mut Vec<FootnoteDef>>,
    ordinal: usize,
}

impl ParseCtx<'_, '_> {
    fn next_ordinal(&mut self) -> usize {
        let ord = self.ordinal;
        self.ordinal += 1;
        ord
    }

    fn shift(&self, range: Range<usize>) -> Range<usize> {
        (range.start + self.base_offset)..(range.end + self.base_offset)
    }

    fn make_block(&mut self, tag: &str, local_span: Range<usize>, kind: BlockKind) -> BlockNode {
        let raw_slice = self.body.get(local_span.clone()).unwrap_or("");
        let ord = self.next_ordinal();
        BlockNode {
            id: stable_block_id(tag, raw_slice, ord),
            source_span: self.shift(local_span),
            kind,
        }
    }

    fn parse_blocks_until(&mut self, stop_tag: Option<fn(&TagEnd) -> bool>) -> Vec<BlockNode> {
        let mut blocks = Vec::new();
        while self.pos < self.events.len() {
            let (ev, range) = &self.events[self.pos];
            if let Event::End(end_tag) = ev
                && stop_tag.is_some_and(|pred| pred(end_tag))
            {
                self.pos += 1;
                break;
            }

            let range = range.clone();
            match ev {
                Event::Start(Tag::Paragraph) => {
                    if let Some(block) = self.parse_paragraph(range) {
                        blocks.push(block);
                    }
                }
                Event::Start(Tag::Heading { level, .. }) => {
                    let level = *level;
                    blocks.push(self.parse_heading(level, range));
                }
                Event::Start(Tag::BlockQuote(bq_kind)) => {
                    let bq_kind = *bq_kind;
                    blocks.push(self.parse_blockquote(bq_kind, range));
                }
                Event::Start(Tag::CodeBlock(kind)) => {
                    let lang = match kind {
                        CodeBlockKind::Fenced(info) => {
                            let first = info.split_whitespace().next().unwrap_or("").trim();
                            if first.is_empty() {
                                None
                            } else {
                                Some(first.to_string())
                            }
                        }
                        CodeBlockKind::Indented => None,
                    };
                    blocks.push(self.parse_code_block(lang, range));
                }
                Event::Start(Tag::List(start_num)) => {
                    let start_num = *start_num;
                    blocks.push(self.parse_list(start_num, range));
                }
                Event::Start(Tag::Table(alignments)) => {
                    let alignments = alignments.clone();
                    blocks.push(self.parse_table(&alignments, range));
                }
                Event::Start(Tag::HtmlBlock) => {
                    blocks.push(self.parse_html_block(range));
                }
                Event::Start(Tag::FootnoteDefinition(label)) => {
                    let label = label.to_string();
                    self.parse_footnote_definition(label, range);
                }
                Event::Rule => {
                    self.pos += 1;
                    blocks.push(self.make_block("rule", range, BlockKind::ThematicBreak));
                }
                Event::DisplayMath(latex) => {
                    let latex = latex.trim().to_string();
                    self.pos += 1;
                    blocks.push(self.make_block("math", range, BlockKind::MathBlock { latex }));
                }
                _ => {
                    self.pos += 1;
                }
            }
        }
        blocks
    }

    fn parse_paragraph(&mut self, para_range: Range<usize>) -> Option<BlockNode> {
        self.pos += 1; // consume Start(Paragraph)

        if let Some(raw_para) = self.body.get(para_range.clone())
            && let Some(latex) = try_extract_bracket_math_block(raw_para)
        {
            self.skip_until_end(|t| matches!(t, TagEnd::Paragraph));
            return Some(self.make_block("math", para_range, BlockKind::MathBlock { latex }));
        }

        // Check for standalone DisplayMath ($$...$$) inside a Paragraph
        let start_pos = self.pos;
        if let Some((Event::DisplayMath(latex), _)) = self.events.get(start_pos)
            && matches!(
                self.events.get(start_pos + 1),
                Some((Event::End(TagEnd::Paragraph), _))
            )
        {
            let latex = latex.trim().to_string();
            self.pos = start_pos + 2;
            return Some(self.make_block("math", para_range, BlockKind::MathBlock { latex }));
        }

        let inlines = self.collect_inlines(|t| matches!(t, TagEnd::Paragraph));
        if inlines.is_empty() {
            return None;
        }
        Some(self.make_block("p", para_range, BlockKind::Paragraph(inlines)))
    }

    fn parse_heading(&mut self, level: HeadingLevel, range: Range<usize>) -> BlockNode {
        self.pos += 1;
        let inlines = self.collect_inlines(|t| matches!(t, TagEnd::Heading(_)));
        let title = plain_text(&inlines);
        let slug = self.slugger.next_slug(&title);
        let level_num = heading_level_u8(level);
        let shifted = self.shift(range.clone());

        if let Some(toc) = self.toc.as_mut() {
            toc.push(TocItem {
                level: level_num,
                title,
                slug: slug.clone(),
                source_span: shifted,
            });
        }

        self.make_block(
            "h",
            range,
            BlockKind::Heading {
                level: level_num,
                slug,
                inlines,
            },
        )
    }

    fn parse_blockquote(
        &mut self,
        bq_kind: Option<BlockQuoteKind>,
        range: Range<usize>,
    ) -> BlockNode {
        self.pos += 1;
        let mut inner_blocks =
            self.parse_blocks_until(Some(|t| matches!(t, TagEnd::BlockQuote(_))));

        if let Some(kind) = bq_kind.map(map_blockquote_kind) {
            return self.make_block(
                "alert",
                range,
                BlockKind::Alert {
                    kind,
                    blocks: inner_blocks,
                },
            );
        }

        if let Some(kind) = promote_alert_marker(&mut inner_blocks) {
            return self.make_block(
                "alert",
                range,
                BlockKind::Alert {
                    kind,
                    blocks: inner_blocks,
                },
            );
        }

        self.make_block("quote", range, BlockKind::BlockQuote(inner_blocks))
    }

    fn parse_code_block(&mut self, language: Option<String>, range: Range<usize>) -> BlockNode {
        self.pos += 1;
        let mut code = String::new();
        let mut code_start: Option<usize> = None;

        while self.pos < self.events.len() {
            let (ev, ev_range) = &self.events[self.pos];
            self.pos += 1;
            match ev {
                Event::End(TagEnd::CodeBlock) => break,
                Event::Text(text) => {
                    if code_start.is_none() {
                        code_start = Some(ev_range.start);
                    }
                    code.push_str(text);
                }
                _ => {}
            }
        }

        if let Some(lang) = language.as_deref() {
            if lang.eq_ignore_ascii_case("mermaid") {
                return self.make_block("mermaid", range, BlockKind::MermaidBlock { source: code });
            }
            if lang.eq_ignore_ascii_case("carousel") {
                let content_offset = self.base_offset + code_start.unwrap_or(range.start);
                let slides = parse_carousel_slides(&code, content_offset);
                return self.make_block("carousel", range, BlockKind::Carousel { slides });
            }
        }

        self.make_block("code", range, BlockKind::CodeBlock { language, code })
    }

    fn parse_list(&mut self, start_num: Option<u64>, range: Range<usize>) -> BlockNode {
        self.pos += 1;
        let ordered = start_num.is_some();
        let start_number = start_num.unwrap_or(1);
        let mut items = Vec::new();

        while self.pos < self.events.len() {
            let (ev, ev_range) = &self.events[self.pos];
            match ev {
                Event::End(TagEnd::List(_)) => {
                    self.pos += 1;
                    break;
                }
                Event::Start(Tag::Item) => {
                    let item_range = ev_range.clone();
                    items.push(self.parse_list_item(item_range));
                }
                _ => {
                    self.pos += 1;
                }
            }
        }

        self.make_block(
            "list",
            range,
            BlockKind::List {
                ordered,
                start_number,
                items,
            },
        )
    }

    fn parse_list_item(&mut self, item_range: Range<usize>) -> ListItem {
        self.pos += 1; // consume Start(Item)
        let mut checked = None;
        let mut checkbox_span = None;
        let mut blocks = Vec::new();
        let mut pending_inlines: Vec<InlineNode> = Vec::new();
        let mut pending_start: Option<usize> = None;

        while self.pos < self.events.len() {
            let (ev, ev_range) = &self.events[self.pos];
            let ev_range = ev_range.clone();
            match ev {
                Event::End(TagEnd::Item) => {
                    self.pos += 1;
                    break;
                }
                Event::TaskListMarker(is_checked) => {
                    checked = Some(*is_checked);
                    checkbox_span = self.locate_checkbox_span(ev_range);
                    self.pos += 1;
                }
                Event::Start(Tag::Paragraph) => {
                    self.flush_pending_inlines(
                        &mut pending_inlines,
                        &mut pending_start,
                        &mut blocks,
                    );
                    if let Some(p) = self.parse_paragraph(ev_range) {
                        blocks.push(p);
                    }
                }
                Event::Start(Tag::List(sub_start)) => {
                    self.flush_pending_inlines(
                        &mut pending_inlines,
                        &mut pending_start,
                        &mut blocks,
                    );
                    let sub_start = *sub_start;
                    blocks.push(self.parse_list(sub_start, ev_range));
                }
                Event::Start(Tag::CodeBlock(kind)) => {
                    self.flush_pending_inlines(
                        &mut pending_inlines,
                        &mut pending_start,
                        &mut blocks,
                    );
                    let lang = match kind {
                        CodeBlockKind::Fenced(info) => {
                            let f = info.split_whitespace().next().unwrap_or("").trim();
                            if f.is_empty() {
                                None
                            } else {
                                Some(f.to_string())
                            }
                        }
                        CodeBlockKind::Indented => None,
                    };
                    blocks.push(self.parse_code_block(lang, ev_range));
                }
                Event::Start(Tag::BlockQuote(bq)) => {
                    self.flush_pending_inlines(
                        &mut pending_inlines,
                        &mut pending_start,
                        &mut blocks,
                    );
                    let bq = *bq;
                    blocks.push(self.parse_blockquote(bq, ev_range));
                }
                _ => {
                    if pending_start.is_none() {
                        pending_start = Some(ev_range.start);
                    }
                    self.consume_single_inline_into(&mut pending_inlines);
                }
            }
        }

        self.flush_pending_inlines(&mut pending_inlines, &mut pending_start, &mut blocks);
        if blocks.is_empty() {
            let _ = item_range;
        }

        ListItem {
            checked,
            checkbox_span,
            blocks,
        }
    }

    fn flush_pending_inlines(
        &mut self,
        pending: &mut Vec<InlineNode>,
        pending_start: &mut Option<usize>,
        blocks: &mut Vec<BlockNode>,
    ) {
        if pending.is_empty() {
            *pending_start = None;
            return;
        }
        let start = pending_start.take().unwrap_or(0);
        let end = self
            .events
            .get(self.pos.saturating_sub(1))
            .map_or(start, |(_, r)| r.end)
            .max(start);
        let inlines = std::mem::take(pending);
        blocks.push(self.make_block("p", start..end, BlockKind::Paragraph(inlines)));
    }

    fn locate_checkbox_span(&self, range: Range<usize>) -> Option<Range<usize>> {
        if let Some(slice) = self.body.get(range.clone()) {
            if matches!(slice, "[ ]" | "[x]" | "[X]") {
                return Some(self.shift(range));
            }
            for pat in ["[ ]", "[x]", "[X]"] {
                if let Some(rel) = slice.find(pat) {
                    let s = range.start + rel;
                    return Some(self.shift(s..(s + 3)));
                }
            }
        }
        None
    }

    fn parse_table(&mut self, raw_alignments: &[Alignment], range: Range<usize>) -> BlockNode {
        self.pos += 1;
        let alignments = raw_alignments.iter().copied().map(map_alignment).collect();
        let mut headers = Vec::new();
        let mut rows = Vec::new();

        while self.pos < self.events.len() {
            let (ev, _) = &self.events[self.pos];
            match ev {
                Event::End(TagEnd::Table) => {
                    self.pos += 1;
                    break;
                }
                Event::Start(Tag::TableHead) => {
                    self.pos += 1;
                    headers = self.parse_table_cells(|t| matches!(t, TagEnd::TableHead));
                }
                Event::Start(Tag::TableRow) => {
                    self.pos += 1;
                    rows.push(self.parse_table_cells(|t| matches!(t, TagEnd::TableRow)));
                }
                _ => {
                    self.pos += 1;
                }
            }
        }

        self.make_block(
            "table",
            range,
            BlockKind::Table {
                alignments,
                headers,
                rows,
            },
        )
    }

    fn parse_table_cells(&mut self, stop_end: fn(&TagEnd) -> bool) -> Vec<Vec<InlineNode>> {
        let mut cells = Vec::new();
        while self.pos < self.events.len() {
            let (ev, _) = &self.events[self.pos];
            match ev {
                Event::End(end_tag) if stop_end(end_tag) => {
                    self.pos += 1;
                    break;
                }
                Event::Start(Tag::TableCell) => {
                    self.pos += 1;
                    cells.push(self.collect_inlines(|t| matches!(t, TagEnd::TableCell)));
                }
                _ => {
                    self.pos += 1;
                }
            }
        }
        cells
    }

    fn parse_html_block(&mut self, range: Range<usize>) -> BlockNode {
        self.pos += 1;
        let mut html = String::new();
        while self.pos < self.events.len() {
            let (ev, _) = &self.events[self.pos];
            self.pos += 1;
            match ev {
                Event::End(TagEnd::HtmlBlock) => break,
                Event::Html(s) | Event::Text(s) => html.push_str(s),
                _ => {}
            }
        }
        self.make_block("html", range, BlockKind::HtmlBlock(html))
    }

    fn parse_footnote_definition(&mut self, label: String, range: Range<usize>) {
        self.pos += 1;
        let blocks = self.parse_blocks_until(Some(|t| matches!(t, TagEnd::FootnoteDefinition)));
        let span = self.shift(range);
        if let Some(footnotes) = self.footnotes.as_mut() {
            footnotes.push(FootnoteDef {
                label,
                blocks,
                source_span: span,
            });
        }
    }

    fn collect_inlines(&mut self, stop_end: fn(&TagEnd) -> bool) -> Vec<InlineNode> {
        let mut out = Vec::new();
        while self.pos < self.events.len() {
            if let Event::End(end_tag) = &self.events[self.pos].0
                && stop_end(end_tag)
            {
                self.pos += 1;
                break;
            }
            self.consume_single_inline_into(&mut out);
        }
        out
    }

    fn consume_single_inline_into(&mut self, out: &mut Vec<InlineNode>) {
        if self.pos >= self.events.len() {
            return;
        }
        let (ev, range) = &self.events[self.pos];
        let range = range.clone();
        match ev {
            Event::Text(text) => {
                if let Some((prefix, math_start)) = open_paren_math(self.body, &range, text)
                    && let Some((math, next_pos, trailing)) =
                        self.try_consume_paren_math(self.pos, math_start)
                {
                    push_text_merged(out, prefix);
                    out.push(InlineNode::MathInline(math));
                    push_text_merged(out, &trailing);
                    self.pos = next_pos;
                    return;
                }
                push_text_merged(out, text);
                self.pos += 1;
            }
            Event::Code(code) => {
                out.push(InlineNode::Code(code.to_string()));
                self.pos += 1;
            }
            Event::InlineMath(latex) => {
                let trailing = self.body.get(range.end..).unwrap_or("");
                if is_valid_inline_math(latex, trailing) {
                    out.push(InlineNode::MathInline(latex.to_string()));
                } else if let Some(raw) = self.body.get(range) {
                    push_text_merged(out, raw);
                }
                self.pos += 1;
            }
            Event::DisplayMath(latex) => {
                out.push(InlineNode::MathInline(latex.to_string()));
                self.pos += 1;
            }
            Event::InlineHtml(html) => {
                push_text_merged(out, html);
                self.pos += 1;
            }
            Event::FootnoteReference(label) => {
                out.push(InlineNode::FootnoteRef(label.to_string()));
                self.pos += 1;
            }
            Event::SoftBreak => {
                out.push(InlineNode::SoftBreak);
                self.pos += 1;
            }
            Event::HardBreak => {
                out.push(InlineNode::HardBreak);
                self.pos += 1;
            }
            Event::Start(Tag::Emphasis) => {
                self.pos += 1;
                let inner = self.collect_inlines(|t| matches!(t, TagEnd::Emphasis));
                out.push(InlineNode::Emphasis(inner));
            }
            Event::Start(Tag::Strong) => {
                self.pos += 1;
                let inner = self.collect_inlines(|t| matches!(t, TagEnd::Strong));
                out.push(InlineNode::Strong(inner));
            }
            Event::Start(Tag::Strikethrough) => {
                self.pos += 1;
                let inner = self.collect_inlines(|t| matches!(t, TagEnd::Strikethrough));
                out.push(InlineNode::Strikethrough(inner));
            }
            Event::Start(Tag::Link {
                dest_url, title, ..
            }) => {
                let url = dest_url.to_string();
                let title = title.to_string();
                self.pos += 1;
                let children = self.collect_inlines(|t| matches!(t, TagEnd::Link));
                out.push(InlineNode::Link {
                    url,
                    title,
                    children,
                });
            }
            Event::Start(Tag::Image {
                dest_url, title, ..
            }) => {
                let url = dest_url.to_string();
                let title = title.to_string();
                self.pos += 1;
                let alt_inlines = self.collect_inlines(|t| matches!(t, TagEnd::Image));
                let alt = plain_text(&alt_inlines);
                out.push(InlineNode::Image { url, title, alt });
            }
            _ => {
                self.pos += 1;
            }
        }
    }

    fn try_consume_paren_math(
        &self,
        start_idx: usize,
        math_start: usize,
    ) -> Option<(String, usize, String)> {
        let mut depth = 0usize;
        let mut idx = start_idx + 1;
        while idx < self.events.len() {
            let (ev, r) = &self.events[idx];
            match ev {
                Event::Start(_) => depth += 1,
                Event::End(_) => {
                    if depth == 0 {
                        return None;
                    }
                    depth -= 1;
                }
                Event::Text(t) if depth == 0 => {
                    if let Some((close_start, trailing)) = close_paren_math(self.body, r, t) {
                        let latex = self.body.get(math_start..close_start)?.trim();
                        if latex.is_empty() {
                            return None;
                        }
                        return Some((latex.to_string(), idx + 1, trailing.to_string()));
                    }
                }
                _ => {}
            }
            idx += 1;
        }
        None
    }

    fn skip_until_end(&mut self, stop_end: fn(&TagEnd) -> bool) {
        let mut depth = 0usize;
        while self.pos < self.events.len() {
            let ev = &self.events[self.pos].0;
            self.pos += 1;
            match ev {
                Event::Start(_) => depth += 1,
                Event::End(t) => {
                    if depth == 0 && stop_end(t) {
                        break;
                    }
                    depth = depth.saturating_sub(1);
                }
                _ => {}
            }
        }
    }
}

fn open_paren_math<'a>(
    body: &str,
    range: &Range<usize>,
    text: &'a str,
) -> Option<(&'a str, usize)> {
    if body.get(range.clone()) == Some(r"\(") {
        return Some(("", range.end));
    }
    if range.start >= 1
        && text.starts_with('(')
        && body.get((range.start - 1)..(range.start + 1)) == Some(r"\(")
    {
        return Some(("", range.start + 1));
    }
    None
}

fn close_paren_math<'a>(
    body: &str,
    range: &Range<usize>,
    text: &'a str,
) -> Option<(usize, &'a str)> {
    if body.get(range.clone()) == Some(r"\)") {
        return Some((range.start, ""));
    }
    if range.start >= 1
        && text.starts_with(')')
        && body.get((range.start - 1)..(range.start + 1)) == Some(r"\)")
    {
        return Some((range.start - 1, &text[1..]));
    }
    None
}

fn push_text_merged(out: &mut Vec<InlineNode>, text: &str) {
    if text.is_empty() {
        return;
    }
    if let Some(InlineNode::Text(prev)) = out.last_mut() {
        prev.push_str(text);
    } else {
        out.push(InlineNode::Text(text.to_string()));
    }
}

fn parse_carousel_slides(raw: &str, base_offset: usize) -> Vec<CarouselSlide> {
    const SEP: &str = "<!-- slide -->";
    let mut slides = Vec::new();
    let mut cursor = 0usize;
    let mut slugger = Slugger::new();

    for (index, segment) in raw.split(SEP).enumerate() {
        let trimmed = segment.trim();
        let lead_ws = segment.len() - segment.trim_start().len();
        let seg_offset = base_offset + cursor + lead_ws;
        let blocks = if trimmed.is_empty() {
            Vec::new()
        } else {
            parse_fragment(trimmed, seg_offset, &mut slugger, None, None)
        };
        slides.push(CarouselSlide { index, blocks });
        cursor += segment.len() + SEP.len();
    }

    slides
}

fn promote_alert_marker(blocks: &mut Vec<BlockNode>) -> Option<AlertKind> {
    let first = blocks.first_mut()?;
    let BlockKind::Paragraph(inlines) = &mut first.kind else {
        return None;
    };
    let Some(InlineNode::Text(first_text)) = inlines.first_mut() else {
        return None;
    };

    let trimmed = first_text.trim_start();
    let (kind, consumed_len) = parse_alert_prefix(trimmed)?;
    let leading_ws = first_text.len() - trimmed.len();
    let after = &first_text[leading_ws + consumed_len..];
    let remainder = after.trim_start_matches([' ', '\t']);

    if remainder.is_empty() {
        inlines.remove(0);
        if matches!(
            inlines.first(),
            Some(InlineNode::SoftBreak | InlineNode::HardBreak)
        ) {
            inlines.remove(0);
        }
    } else {
        *first_text = remainder.to_string();
    }

    if inlines.is_empty() {
        blocks.remove(0);
    }

    Some(kind)
}

fn parse_alert_prefix(text: &str) -> Option<(AlertKind, usize)> {
    let candidates = [
        ("[!NOTE]", AlertKind::Note),
        ("[!TIP]", AlertKind::Tip),
        ("[!IMPORTANT]", AlertKind::Important),
        ("[!WARNING]", AlertKind::Warning),
        ("[!CAUTION]", AlertKind::Caution),
    ];

    for (marker, kind) in candidates {
        if let Some(prefix) = text.get(..marker.len())
            && prefix.eq_ignore_ascii_case(marker)
            && text
                .get(marker.len()..)
                .and_then(|rest| rest.chars().next())
                .is_none_or(char::is_whitespace)
        {
            return Some((kind, marker.len()));
        }
    }
    None
}

fn map_blockquote_kind(kind: BlockQuoteKind) -> AlertKind {
    match kind {
        BlockQuoteKind::Note => AlertKind::Note,
        BlockQuoteKind::Tip => AlertKind::Tip,
        BlockQuoteKind::Important => AlertKind::Important,
        BlockQuoteKind::Warning => AlertKind::Warning,
        BlockQuoteKind::Caution => AlertKind::Caution,
    }
}

fn map_alignment(align: Alignment) -> ColumnAlign {
    match align {
        Alignment::None => ColumnAlign::None,
        Alignment::Left => ColumnAlign::Left,
        Alignment::Center => ColumnAlign::Center,
        Alignment::Right => ColumnAlign::Right,
    }
}

fn heading_level_u8(level: HeadingLevel) -> u8 {
    match level {
        HeadingLevel::H1 => 1,
        HeadingLevel::H2 => 2,
        HeadingLevel::H3 => 3,
        HeadingLevel::H4 => 4,
        HeadingLevel::H5 => 5,
        HeadingLevel::H6 => 6,
    }
}

#[cfg(test)]
mod tests {
    use super::{find_block_for_byte, parse_document};
    use crate::ir::{AlertKind, BlockKind, ColumnAlign, InlineNode};

    #[test]
    fn parses_alerts_and_math_and_currency_guards() {
        let src = "\
> [!note]\n\
> Lowercase alert\n\
\n\
Price is $100 or \\$50 or $ 200, while $E = mc^2$ and \\(a^2 + b^2 = c^2\\) are math.\n\
\n\
\\[\n\
\\int_0^1 x\\,dx\n\
\\]\n";
        let doc = parse_document(src);
        assert_eq!(doc.blocks.len(), 3);
        assert!(matches!(
            &doc.blocks[0].kind,
            BlockKind::Alert {
                kind: AlertKind::Note,
                ..
            }
        ));
        if let BlockKind::Paragraph(inlines) = &doc.blocks[1].kind {
            let math_count = inlines
                .iter()
                .filter(|n| matches!(n, InlineNode::MathInline(_)))
                .count();
            assert_eq!(math_count, 2);
        } else {
            assert!(matches!(doc.blocks[1].kind, BlockKind::Paragraph(_)));
        }
        assert!(matches!(
            &doc.blocks[2].kind,
            BlockKind::MathBlock { latex } if latex.contains("\\int_0^1")
        ));
    }

    #[test]
    fn binary_search_finds_block_and_progress() {
        let src = "# Title\n\nFirst paragraph.\n\n| A | B |\n| :--- | ---: |\n| 1 | 2 |\n";
        let doc = parse_document(src);
        assert_eq!(doc.blocks.len(), 3);
        assert!(matches!(
            &doc.blocks[2].kind,
            BlockKind::Table { alignments, .. }
            if alignments == &[ColumnAlign::Left, ColumnAlign::Right]
        ));
        let table_mid = usize::midpoint(
            doc.blocks[2].source_span.start,
            doc.blocks[2].source_span.end,
        );
        let found = find_block_for_byte(&doc.blocks, table_mid);
        assert!(matches!(found, Some((2, r)) if (0.1..=0.9).contains(&r)));
    }
}
