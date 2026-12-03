mod block;
mod inline;
mod kind;
mod marker;
mod reader;
mod span;
mod style;
mod table;

pub use block::PlanBlock;
pub use kind::BlockKind;
pub use marker::ItemMarker;
pub use reader::blocks_of;
pub use span::Span;
pub use style::SpanStyle;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn headings_paragraphs_and_rules_are_blocks() {
        let blocks = blocks_of("## Refactor the reducer ##\n\nSplit the\nreducer.\n\n---\n# Done");

        assert_eq!(
            kinds(&blocks),
            [
                BlockKind::Heading {
                    level: 2,
                    spans: inline::spans_of("Refactor the reducer"),
                },
                BlockKind::Paragraph(inline::spans_of("Split the reducer.")),
                BlockKind::Rule,
                BlockKind::Heading {
                    level: 1,
                    spans: inline::spans_of("Done"),
                },
            ]
        );
    }

    #[test]
    fn items_keep_their_marker_and_their_depth() {
        let blocks = blocks_of(
            "1. Split `advance`\n   - by kind\n     - [x] events\n   - [ ] intents\n2) Move\n   the rules\n- last",
        );

        let items: Vec<_> = blocks
            .iter()
            .map(|block| match &block.kind {
                BlockKind::Item {
                    depth,
                    marker,
                    spans,
                } => (*depth, *marker, text_of(spans)),
                other => panic!("an item, not {other:?}"),
            })
            .collect();
        assert_eq!(
            items,
            [
                (0, ItemMarker::Ordered(1), "Split advance".to_owned()),
                (1, ItemMarker::Bullet, "by kind".to_owned()),
                (2, ItemMarker::Task { is_done: true }, "events".to_owned()),
                (1, ItemMarker::Task { is_done: false }, "intents".to_owned()),
                (0, ItemMarker::Ordered(2), "Move the rules".to_owned()),
                (0, ItemMarker::Bullet, "last".to_owned()),
            ]
        );
    }

    #[test]
    fn a_fence_keeps_its_lines_as_they_are_until_it_closes_or_the_plan_ends() {
        let blocks = blocks_of("```rust\nfn a() {\n    *b*\n}\n```\ntext\n~~~\nopen");

        assert_eq!(
            kinds(&blocks),
            [
                BlockKind::Code("fn a() {\n    *b*\n}".to_owned()),
                BlockKind::Paragraph(inline::spans_of("text")),
                BlockKind::Code("open".to_owned()),
            ]
        );
    }

    #[test]
    fn quoted_lines_are_marked_as_quoted() {
        let blocks = blocks_of("> Nothing changes\n> for the app.\n\nAfter");

        assert_eq!(blocks.len(), 2);
        assert!(blocks[0].is_quoted);
        assert_eq!(
            blocks[0].kind,
            BlockKind::Paragraph(inline::spans_of("Nothing changes for the app."))
        );
        assert!(!blocks[1].is_quoted);
    }

    #[test]
    fn a_table_is_its_header_and_its_rows() {
        let blocks =
            blocks_of("| File | Change |\n|---|:---:|\n| `a.rs` | split |\n| b.rs |\n\nAfter");

        let BlockKind::Table(rows) = &blocks[0].kind else {
            panic!("a table");
        };
        assert_eq!(rows.len(), 3);
        assert_eq!(
            rows[0],
            [inline::spans_of("File"), inline::spans_of("Change")]
        );
        assert_eq!(rows[2], [inline::spans_of("b.rs"), Vec::new()]);
        assert_eq!(blocks.len(), 2);
    }

    #[test]
    fn a_line_with_a_bar_and_no_separator_is_a_paragraph() {
        assert_eq!(
            kinds(&blocks_of("a | b\nc")),
            [BlockKind::Paragraph(inline::spans_of("a | b c"))]
        );
    }

    fn kinds(blocks: &[PlanBlock]) -> Vec<BlockKind> {
        blocks.iter().map(|block| block.kind.clone()).collect()
    }

    fn text_of(spans: &[Span]) -> String {
        spans.iter().map(|span| span.text.as_str()).collect()
    }
}
