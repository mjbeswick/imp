//! The one box function: every box in the interface is drawn here.
//!
//! A box is a top edge, its body rows, and a bottom edge. Each edge is a full-width row of `EDGE`,
//! UPPER HALF BLOCK, which fills the upper half of its cell. Each edge's colours split its cell into
//! two exact halves, so the box starts and ends at a half-cell line.

use super::{unpaint, Palette};
use crate::theme::Slot;

/// The edge glyph, U+2580 UPPER HALF BLOCK: an exact half cell.
pub(crate) const EDGE: char = '\u{2580}';

/// The indent of every input and footer row: two columns of panel fill, where the bar used to be.
pub(crate) const INDENT: &str = "  ";

/// Draw a box `cols` cells wide: a top edge, each body row filled across the full width with the
/// panel, and a bottom edge. The body rows are already painted and no wider than `cols`. The same
/// palette, body, and width always give the same rows.
pub(crate) fn draw_box(palette: &Palette, body: &[String], cols: usize) -> Vec<String> {
    let mut rows = Vec::with_capacity(body.len() + 2);
    rows.push(top_edge(palette, cols));
    rows.extend(body.iter().map(|row| fill_row(palette, row, cols)));
    rows.push(bottom_edge(palette, cols));
    rows
}

/// The top edge. The window colour is the glyph's foreground, so it fills the upper half of each cell,
/// and the panel is the cell background, so it fills the lower half, facing the body.
fn top_edge(palette: &Palette, cols: usize) -> String {
    let glyphs = EDGE.to_string().repeat(cols);
    if !palette.on {
        return glyphs;
    }
    let window = palette.theme.rgb(Slot::Background);
    format!(
        "{}{}{glyphs}\x1b[0m",
        foreground(palette, window),
        palette.background(palette.panel_rgb())
    )
}

/// The bottom edge. The panel is the glyph's foreground, so it fills the upper half of each cell, facing
/// the body above it, and the terminal's own background shows in the lower half.
fn bottom_edge(palette: &Palette, cols: usize) -> String {
    let glyphs = EDGE.to_string().repeat(cols);
    if !palette.on {
        return glyphs;
    }
    format!(
        "{}{glyphs}\x1b[0m",
        foreground(palette, palette.panel_rgb())
    )
}

/// A painted row across the full width on the panel fill. Plain with colour off, where there is no fill.
pub(crate) fn fill_row(palette: &Palette, painted: &str, cols: usize) -> String {
    let bg = palette.panel_bg();
    if bg.is_empty() {
        return painted.to_string();
    }
    let used = unpaint(painted).chars().count();
    // Every reset in the row also clears the fill, so the fill comes back after it.
    let kept = painted.replace("\x1b[0m", &format!("\x1b[0m{bg}"));
    format!("{bg}{kept}{}\x1b[0m", " ".repeat(cols.saturating_sub(used)))
}

/// The escape that sets `rgb` as the foreground, in truecolor or the 256-colour fallback.
fn foreground(palette: &Palette, rgb: [u8; 3]) -> String {
    if palette.truecolor {
        format!("\x1b[38;2;{};{};{}m", rgb[0], rgb[1], rgb[2])
    } else {
        format!("\x1b[38;5;{}m", crate::theme::to_256(rgb))
    }
}
