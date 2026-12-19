//! Checks made on a tree before it is handed to one of comrak's formatters.
//!
//! The formatters read some of a node's details from the node above it: a list
//! item's marker from its list, a table cell's alignment from its table. They
//! panic when that node is not there, and a panic reaches Ruby as a `fatal`
//! error, which cannot be rescued. A tree built or rearranged in Ruby can put a
//! node anywhere, and any node can be rendered on its own, so the placements a
//! formatter relies on are checked here first, and one that does not hold
//! raises a `RuntimeError` instead.
//!
//! Each formatter has its own check, covering only what that formatter panics
//! on, so that everything that rendered before still renders: an item on its
//! own is still `<li>` in HTML.

use comrak::nodes::{AstNode, NodeValue};
use magnus::Ruby;

fn error(ruby: &Ruby, format: &str, rule: &str) -> magnus::Error {
    magnus::Error::new(
        ruby.exception_runtime_error(),
        format!("cannot convert into {format}: {rule}"),
    )
}

/// Whether `node` is the child of a node whose value `accepts` holds for.
fn child_of<'a>(node: &'a AstNode<'a>, accepts: fn(&NodeValue) -> bool) -> bool {
    node.parent()
        .is_some_and(|parent| accepts(&parent.data.borrow().value))
}

fn is_table(value: &NodeValue) -> bool {
    matches!(value, NodeValue::Table(_))
}

/// The row a table cell is in, and whether that row is the header.
fn row_of<'a>(cell: &'a AstNode<'a>) -> Option<(&'a AstNode<'a>, bool)> {
    let row = cell.parent()?;
    let header = match row.data.borrow().value {
        NodeValue::TableRow(ref table_row) => table_row.header,
        _ => return None,
    };

    Some((row, header))
}

/// Fails if comrak's CommonMark formatter would panic on a node under `root`.
///
/// `tables` is the `table` extension option. Without it the formatter passes
/// over table nodes, so there is nothing about them to check.
pub fn check_commonmark<'a>(
    ruby: &Ruby,
    root: &'a AstNode<'a>,
    tables: bool,
) -> Result<(), magnus::Error> {
    for node in root.descendants() {
        let rule = match node.data.borrow().value {
            NodeValue::Item(_)
                if !child_of(node, |parent| matches!(parent, NodeValue::List(_))) =>
            {
                "an item node must be the child of a list node"
            }
            NodeValue::DescriptionItem(_)
                if !child_of(node, |parent| matches!(parent, NodeValue::DescriptionList)) =>
            {
                "a description_item node must be the child of a description_list node"
            }
            NodeValue::DescriptionDetails
                if !child_of(node, |parent| {
                    matches!(parent, NodeValue::DescriptionItem(_))
                }) =>
            {
                "a description_details node must be the child of a description_item node"
            }
            NodeValue::TableCell if tables => match row_of(node) {
                None => "a table_cell node must be the child of a table_row node",
                // The delimiter row under the header is written from the
                // table's alignments.
                Some((row, true)) if !child_of(row, is_table) => {
                    "a table_header node must be the child of a table node"
                }
                Some(_) => continue,
            },
            _ => continue,
        };

        return Err(error(ruby, "commonmark", rule));
    }

    Ok(())
}

/// Fails if comrak's HTML formatter would panic on a node under `root`.
pub fn check_html<'a>(ruby: &Ruby, root: &'a AstNode<'a>) -> Result<(), magnus::Error> {
    for node in root.descendants() {
        if !matches!(node.data.borrow().value, NodeValue::TableCell) {
            continue;
        }

        // Every cell is written with its column's alignment, which the table holds.
        if !row_of(node).is_some_and(|(row, _)| child_of(row, is_table)) {
            return Err(error(
                ruby,
                "html",
                "a table_cell node must be the child of a table_row node in a table node",
            ));
        }
    }

    Ok(())
}
