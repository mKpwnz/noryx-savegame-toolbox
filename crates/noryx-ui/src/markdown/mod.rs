//! Bounded CommonMark documents rendered with the shared native text/theme components.
use std::{ops::Range, sync::Arc};
mod parse;
mod view;
const MAX_INPUT: usize = 64 * 1024;
const MAX_EVENTS: usize = 16_384;
const MAX_BLOCKS: usize = 512;
#[derive(Clone, Debug, Default)]
struct Mark {
    bold: u8,
    italic: u8,
    strike: u8,
    code: bool,
    link: Option<Arc<str>>,
}
#[derive(Debug)]
struct Span {
    range: Range<usize>,
    mark: Mark,
}
#[derive(Debug)]
enum Kind {
    Paragraph,
    Heading(u8),
    Item(String),
    Code,
    Rule,
}
#[derive(Debug)]
struct Block {
    kind: Kind,
    text: String,
    spans: Vec<Span>,
    indent: usize,
    quote: bool,
}
#[derive(Debug, Default)]
pub struct Document {
    blocks: Vec<Block>,
    pub shortened: bool,
}
impl Document {
    pub fn is_empty(&self) -> bool {
        self.blocks.is_empty()
    }
}
#[cfg(test)]
mod tests;
