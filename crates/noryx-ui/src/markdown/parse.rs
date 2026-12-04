use super::*;
use pulldown_cmark::{Event, Options, Parser, Tag, TagEnd};
#[derive(Default)]
struct Builder {
    document: Document,
    current: Option<Block>,
    mark: Mark,
    lists: Vec<Option<u64>>,
    quotes: u8,
}
impl Document {
    pub fn parse(source: &str) -> Self {
        let end = source.floor_char_boundary(source.len().min(MAX_INPUT));
        let mut builder = Builder::default();
        builder.document.shortened = end < source.len();
        let parser = Parser::new_ext(
            &source[..end],
            Options::ENABLE_STRIKETHROUGH | Options::ENABLE_TASKLISTS,
        );
        let mut events = 0;
        for event in parser.take(MAX_EVENTS) {
            events += 1;
            if !builder.accept(event) {
                builder.document.shortened = true;
                break;
            }
        }
        builder.document.shortened |= events == MAX_EVENTS;
        builder.flush();
        builder.document
    }
}
impl Builder {
    fn flush(&mut self) {
        if let Some(block) = self.current.take()
            && (!block.text.is_empty() || matches!(block.kind, Kind::Rule))
            && self.document.blocks.len() < MAX_BLOCKS
        {
            self.document.blocks.push(block);
        }
    }
    fn begin(&mut self, kind: Kind) {
        self.flush();
        self.current = Some(Block {
            kind,
            text: String::new(),
            spans: Vec::new(),
            indent: self.lists.len().saturating_sub(1).min(16),
            quote: self.quotes > 0,
        });
    }
    fn text(&mut self, value: &str, code: bool) {
        if self.current.is_none() {
            self.begin(Kind::Paragraph);
        }
        let Some(block) = self.current.as_mut() else {
            return;
        };
        let start = block.text.len();
        block.text.push_str(value);
        let mut mark = self.mark.clone();
        mark.code |= code;
        block.spans.push(Span {
            range: start..block.text.len(),
            mark,
        });
    }
    fn accept(&mut self, event: Event<'_>) -> bool {
        if self.document.blocks.len() >= MAX_BLOCKS {
            return false;
        }
        match event {
            Event::Start(tag) => return self.start(tag),
            Event::End(tag) => self.end(tag),
            Event::Text(text) => self.text(&text, false),
            Event::Code(text) | Event::InlineMath(text) | Event::DisplayMath(text) => {
                self.text(&text, true)
            }
            Event::SoftBreak => self.text(" ", false),
            Event::HardBreak => self.text("\n", false),
            Event::Rule => {
                self.begin(Kind::Rule);
                self.flush();
            }
            Event::TaskListMarker(checked) => self.text(if checked { "☑ " } else { "☐ " }, false),
            Event::Html(_) | Event::InlineHtml(_) | Event::FootnoteReference(_) => (),
        }
        true
    }
    fn start(&mut self, tag: Tag<'_>) -> bool {
        match tag {
            Tag::Heading { level, .. } => self.begin(Kind::Heading(level as u8)),
            Tag::Paragraph if self.current.is_none() => self.begin(Kind::Paragraph),
            Tag::CodeBlock(_) => self.begin(Kind::Code),
            Tag::List(start) => {
                if self.lists.len() >= 32 {
                    return false;
                }
                self.flush();
                self.lists.push(start);
            }
            Tag::Item => {
                let marker = match self.lists.last_mut() {
                    Some(Some(number)) => {
                        let value = format!("{number}.");
                        *number = number.saturating_add(1);
                        value
                    }
                    _ => "•".into(),
                };
                self.begin(Kind::Item(marker));
            }
            Tag::BlockQuote(_) => {
                self.flush();
                self.quotes = self.quotes.saturating_add(1);
            }
            Tag::Strong => self.mark.bold = self.mark.bold.saturating_add(1),
            Tag::Emphasis => self.mark.italic = self.mark.italic.saturating_add(1),
            Tag::Strikethrough => self.mark.strike = self.mark.strike.saturating_add(1),
            Tag::Link { dest_url, .. } => self.mark.link = safe_link(&dest_url),
            _ => (),
        }
        true
    }
    fn end(&mut self, tag: TagEnd) {
        match tag {
            TagEnd::Paragraph | TagEnd::Heading(_) | TagEnd::Item | TagEnd::CodeBlock => {
                self.flush()
            }
            TagEnd::List(_) => {
                self.flush();
                self.lists.pop();
            }
            TagEnd::BlockQuote(_) => {
                self.flush();
                self.quotes = self.quotes.saturating_sub(1);
            }
            TagEnd::Strong => self.mark.bold = self.mark.bold.saturating_sub(1),
            TagEnd::Emphasis => self.mark.italic = self.mark.italic.saturating_sub(1),
            TagEnd::Strikethrough => self.mark.strike = self.mark.strike.saturating_sub(1),
            TagEnd::Link => self.mark.link = None,
            _ => (),
        }
    }
}
fn safe_link(url: &str) -> Option<Arc<str>> {
    (url.len() <= 2048 && (url.starts_with("https://") || url.starts_with("http://")))
        .then(|| Arc::from(url))
}
