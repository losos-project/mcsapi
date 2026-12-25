//! Where each indent guide starts and how long it is, worked out from the rows' depths.

use gpui::Point;
use smallvec::SmallVec;
use std::cmp::Ordering;

/// Represents the layout information for an indent guide.
#[derive(Debug, PartialEq, Eq, Hash)]
pub struct IndentGuideLayout {
    /// The starting position of the indent guide, where x is the indentation level
    /// and y is the starting row.
    pub offset: Point<usize>,
    /// The length of the indent guide in rows.
    pub length: usize,
    /// Indicates whether the indent guide continues beyond the visible bounds.
    pub continues_offscreen: bool,
}

pub(super) fn compute_indent_guides(
    indents: &[usize],
    offset: usize,
    includes_trailing_indent: bool,
) -> SmallVec<[IndentGuideLayout; 12]> {
    let mut indent_guides = SmallVec::<[IndentGuideLayout; 12]>::new();
    let mut indent_stack = SmallVec::<[IndentGuideLayout; 8]>::new();

    let mut min_depth = usize::MAX;
    for (row, &depth) in indents.iter().enumerate() {
        if includes_trailing_indent && row == indents.len() - 1 {
            continue;
        }

        let current_row = row + offset;
        let current_depth = indent_stack.len();
        if depth < min_depth {
            min_depth = depth;
        }

        match depth.cmp(&current_depth) {
            Ordering::Less => {
                for _ in 0..(current_depth - depth) {
                    if let Some(guide) = indent_stack.pop() {
                        indent_guides.push(guide);
                    }
                }
            }
            Ordering::Greater => {
                for new_depth in current_depth..depth {
                    indent_stack.push(IndentGuideLayout {
                        offset: Point::new(new_depth, current_row),
                        length: current_row,
                        continues_offscreen: false,
                    });
                }
            }
            Ordering::Equal => {}
        }

        for indent in &mut indent_stack {
            indent.length = current_row - indent.offset.y + 1;
        }
    }

    indent_guides.extend(indent_stack);

    for guide in &mut indent_guides {
        if includes_trailing_indent
            && guide.offset.y + guide.length == offset + indents.len().saturating_sub(1)
        {
            guide.continues_offscreen = indents
                .last()
                .is_some_and(|last_indent| guide.offset.x < *last_indent);
        }
    }

    indent_guides
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    /// A guide at `depth` that starts at `row`.
    fn guide(depth: usize, row: usize, length: usize) -> IndentGuideLayout {
        IndentGuideLayout {
            offset: Point::new(depth, row),
            length,
            continues_offscreen: false,
        }
    }

    fn offscreen_guide(depth: usize, row: usize, length: usize) -> IndentGuideLayout {
        IndentGuideLayout {
            continues_offscreen: true,
            ..guide(depth, row, length)
        }
    }

    #[track_caller]
    fn assert_guides<const N: usize>(
        indents: &[usize],
        includes_trailing_indent: bool,
        expected: [IndentGuideLayout; N],
    ) {
        assert_eq!(
            compute_indent_guides(indents, 0, includes_trailing_indent)
                .into_iter()
                .collect::<HashSet<_>>(),
            HashSet::from(expected),
        );
    }

    #[test]
    fn test_compute_indent_guides() {
        assert_guides(&[0, 1, 2, 2, 1, 0], false, [guide(0, 1, 4), guide(1, 2, 2)]);
        assert_guides(&[2, 2, 2, 1, 1], false, [guide(0, 0, 5), guide(1, 0, 3)]);
        assert_guides(
            &[1, 2, 3, 2, 1],
            false,
            [guide(0, 0, 5), guide(1, 1, 3), guide(2, 2, 1)],
        );
        assert_guides(&[0, 1, 0], true, [guide(0, 1, 1)]);
        assert_guides(&[0, 1, 1], true, [offscreen_guide(0, 1, 1)]);
        assert_guides(&[0, 1, 2], true, [offscreen_guide(0, 1, 1)]);
    }
}
