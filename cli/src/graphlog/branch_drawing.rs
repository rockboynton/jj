// Copyright 2026 The Jujutsu Authors
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
// https://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.

//! Graph prefix lines drawn with the branch drawing symbols, U+F5D0 to U+F60D.
//!
//! These symbols are in the Private Use Area. Terminals such as Kitty and Ghostty draw them, so
//! that the lines of a graph join with no gaps. See
//! <https://github.com/kovidgoyal/kitty/pull/7681>.

use renderdag::LinkLine;
use renderdag::pipeline::row_shape_to_prefix_lines::box_drawing::BoxDrawingGlyphSet;
use renderdag::pipeline::row_shape_to_prefix_lines::box_drawing::Curved;
use renderdag::pipeline::types::GraphRowShape;

// The pairs of cell edges that a line in a link line cell joins.
const UP_DOWN: u8 = 1 << 0;
const UP_LEFT: u8 = 1 << 1;
const UP_RIGHT: u8 = 1 << 2;
const DOWN_LEFT: u8 = 1 << 3;
const DOWN_RIGHT: u8 = 1 << 4;
const LEFT_RIGHT: u8 = 1 << 5;

const HORIZONTAL: &str = "\u{f5d0}";

const SYMBOLS: [(u8, &str); 25] = [
    (LEFT_RIGHT, HORIZONTAL),
    (DOWN_RIGHT, "\u{f5d6}"),
    (DOWN_LEFT, "\u{f5d7}"),
    (UP_RIGHT, "\u{f5d8}"),
    (UP_LEFT, "\u{f5d9}"),
    (UP_DOWN | UP_RIGHT, "\u{f5da}"),
    (UP_DOWN | DOWN_RIGHT, "\u{f5db}"),
    (UP_RIGHT | DOWN_RIGHT, "\u{f5dc}"),
    (UP_DOWN | UP_LEFT, "\u{f5dd}"),
    (UP_DOWN | DOWN_LEFT, "\u{f5de}"),
    (DOWN_LEFT | UP_LEFT, "\u{f5df}"),
    (LEFT_RIGHT | DOWN_LEFT, "\u{f5e0}"),
    (LEFT_RIGHT | DOWN_RIGHT, "\u{f5e1}"),
    (DOWN_RIGHT | DOWN_LEFT, "\u{f5e2}"),
    (LEFT_RIGHT | UP_LEFT, "\u{f5e3}"),
    (LEFT_RIGHT | UP_RIGHT, "\u{f5e4}"),
    (UP_RIGHT | UP_LEFT, "\u{f5e5}"),
    (UP_DOWN | UP_RIGHT | UP_LEFT, "\u{f5e6}"),
    (UP_DOWN | DOWN_RIGHT | DOWN_LEFT, "\u{f5e7}"),
    (LEFT_RIGHT | DOWN_LEFT | UP_LEFT, "\u{f5e8}"),
    (LEFT_RIGHT | UP_RIGHT | DOWN_RIGHT, "\u{f5e9}"),
    (UP_DOWN | DOWN_RIGHT | UP_LEFT, "\u{f5ea}"),
    (UP_DOWN | DOWN_LEFT | UP_RIGHT, "\u{f5eb}"),
    (LEFT_RIGHT | DOWN_RIGHT | UP_LEFT, "\u{f5ec}"),
    (LEFT_RIGHT | DOWN_LEFT | UP_RIGHT, "\u{f5ed}"),
];

/// The branch drawing glyph set for renderdag's box drawing renderer.
///
/// [`BoxDrawingGlyphSet::GLYPHS`] has one entry for some shapes that need different branch
/// symbols, such as a fork and a merge into a vertical line. So [`Branch::link_glyph`] chooses the
/// symbol for each fork and merge. renderdag draws the other cells from [`Branch::GLYPHS`], which
/// is the curved set with branch symbols for the horizontal line, the vertical line, and the
/// termination. Ancestor lines use the dashed curved symbols, because the branch set has no dashed
/// line.
pub enum Branch {}

impl BoxDrawingGlyphSet for Branch {
    // The indexes follow the order of renderdag's private `glyph` module.
    const GLYPHS: &'static [&'static str; 15] = &{
        let mut glyphs = *Curved::GLYPHS;
        glyphs[1] = "\u{f5d0}\u{f5d0}"; // horizontal
        glyphs[2] = "\u{f5d1} "; // parent
        glyphs[13] = "\u{f5d4} "; // termination, a line that fades out
        glyphs
    };

    fn link_glyph<N>(
        _row: &GraphRowShape<N>,
        _column: usize,
        cell: LinkLine,
    ) -> Option<(&'static str, LinkLine)> {
        let joins = link_joins(cell);
        // No symbol draws a vertical line through a horizontal line with a fork or a merge. In
        // such a cell, the symbol shows the vertical line, as at a plain crossing. The segments
        // still include the horizontal line, so the connector to the right keeps its color.
        let drawn = if symbol(joins).is_some() {
            joins
        } else {
            joins & !LEFT_RIGHT
        };
        let symbol = symbol(drawn)?;
        Some((symbol, segments(cell, joins)))
    }
}

/// The joined edges of each link line segment, other than the vertical line.
const EDGES: [(u8, LinkLine); 5] = [
    (UP_LEFT, LinkLine::LEFT_MERGE),
    (UP_RIGHT, LinkLine::RIGHT_MERGE),
    (DOWN_LEFT, LinkLine::LEFT_FORK),
    (DOWN_RIGHT, LinkLine::RIGHT_FORK),
    (LEFT_RIGHT, LinkLine::HORIZONTAL),
];

/// The segments of `cell` that the symbol for `joins` draws. renderdag colors the symbol from them.
fn segments(cell: LinkLine, joins: u8) -> LinkLine {
    EDGES
        .iter()
        .filter(|(edges, _)| joins & edges != 0)
        .fold(cell & LinkLine::VERTICAL, |segments, (_, segment)| {
            segments | *segment
        })
}

fn link_joins(cell: LinkLine) -> u8 {
    let vertical = if cell.intersects(LinkLine::VERTICAL) {
        UP_DOWN
    } else {
        0
    };
    EDGES
        .iter()
        .filter(|(_, segment)| cell.intersects(*segment))
        .fold(vertical, |joins, (edges, _)| joins | edges)
}

fn symbol(joins: u8) -> Option<&'static str> {
    SYMBOLS
        .iter()
        .find(|(set, _)| *set == joins)
        .map(|(_, symbol)| *symbol)
}
