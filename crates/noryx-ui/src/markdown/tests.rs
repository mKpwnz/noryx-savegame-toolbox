use super::*;
#[test]
fn commonmark_preserves_unicode_and_formats_headings_lists_and_inline_text() {
    let doc = Document::parse(
        "# Änderungen\n\n- Add **hardware** and *more*.\n- Read [guide](https://example.com).\n\n`code`\n\n```text\n**literal**\n```\n",
    );
    assert!(matches!(doc.blocks[0].kind, Kind::Heading(1)));
    assert_eq!(doc.blocks[0].text, "Änderungen");
    assert!(matches!(doc.blocks[1].kind, Kind::Item(_)));
    assert_eq!(doc.blocks[1].text, "Add hardware and more.");
    assert!(doc.blocks[1].spans.iter().any(|span| span.mark.bold > 0 && &doc.blocks[1].text[span.range.clone()] == "hardware"));
    assert!(
        doc.blocks[2]
            .spans
            .iter()
            .any(|span| span.mark.link.as_deref() == Some("https://example.com"))
    );
    assert!(matches!(doc.blocks.last().unwrap().kind, Kind::Code));
    assert!(doc.blocks.last().unwrap().text.contains("**literal**"));
}
#[test]
fn untrusted_notes_do_not_enable_html_images_or_executable_links_and_are_bounded() {
    let doc = Document::parse(
        "<script>unsafe()</script>\n\n[bad](javascript:alert) ![Preview](https://example.com/a.png)\n\n",
    );
    assert!(
        !doc.blocks
            .iter()
            .any(|block| block.text.contains("unsafe()"))
    );
    assert!(
        doc.blocks
            .iter()
            .flat_map(|block| &block.spans)
            .all(|span| span.mark.link.is_none())
    );
    let oversized = Document::parse(&"Ä".repeat(MAX_INPUT));
    assert!(oversized.shortened);
    let many = Document::parse(&"a\n\n".repeat(MAX_BLOCKS + 20));
    assert!(many.shortened && many.blocks.len() <= MAX_BLOCKS);
    assert!(Document::parse("").is_empty());
}
