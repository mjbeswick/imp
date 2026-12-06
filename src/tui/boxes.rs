//! The one box function: every box in the interface is drawn here.
//!
//! A box is a top edge, its body rows, and a bottom edge. Each edge is a full-width row of one half-block
//! glyph: the top edge is `TOP_EDGE`, LOWER HALF BLOCK, and the bottom edge is `EDGE`, UPPER HALF BLOCK.
//! Each edge is drawn in the panel colour on the terminal's own background, so the box starts and ends at a
//! half-cell line.

use super::{unpaint, Palette};

/// The bottom edge's glyph, U+2580 UPPER HALF BLOCK: an exact half cell.
pub(crate) const EDGE: char = '\u{2580}';

/// The top edge's glyph, U+2584 LOWER HALF BLOCK: an exact half cell, filled in the lower half.
pub(crate) const TOP_EDGE: char = '\u{2584}';

/// The divider's glyph, U+2500 BOX DRAWINGS LIGHT HORIZONTAL: a full-width rule. It stands in for the top
/// edge while the autocomplete menu is open, as the line between the menu and the prompt.
pub(crate) const DIVIDER: char = '\u{2500}';

/// The prompt box's horizontal padding in columns: the panel fill at the left of every body row. The input's
/// column, the footer's column, and the input's wrap width all follow from it.
pub(crate) const PAD: usize = 1;

/// The indent of every input and footer row: `PAD` columns of panel fill, where the bar used to be.
pub(crate) fn indent() -> String {
    " ".repeat(PAD)
}

/// Draw a box `cols` cells wide: a top row, each body row filled across the full width with the
/// panel, and a bottom edge. The top row is the top edge, or the divider when `gap` is set. The body
/// rows are already painted and no wider than `cols`. The same palette, body, width, and flag always give
/// the same rows.
pub(crate) fn draw_box(palette: &Palette, body: &[String], cols: usize, gap: bool) -> Vec<String> {
    let mut rows = Vec::with_capacity(body.len() + 2);
    rows.push(if gap { divider(palette, cols) } else { top_edge(palette, cols) });
    rows.extend(body.iter().map(|row| fill_row(palette, row, cols)));
    rows.push(bottom_edge(palette, cols));
    rows
}

/// The top edge. The panel is the glyph's foreground, so it fills the lower half of each cell, facing the
/// body below, and no background is set, so the upper half shows the terminal's own background. The theme's
/// background colour is not used: it can differ from the terminal's real background.
pub(crate) fn top_edge(palette: &Palette, cols: usize) -> String {
    top_edge_on(palette, cols, palette.panel_rgb())
}

/// Draw the lower half in the colour of the surface immediately below the edge.
pub(crate) fn top_edge_on(palette: &Palette, cols: usize, surface: [u8; 3]) -> String {
    let glyphs = TOP_EDGE.to_string().repeat(cols);
    if !palette.on {
        return glyphs;
    }
    format!(
        "{}{glyphs}\x1b[0m",
        foreground(palette, surface)
    )
}

/// The divider: a light horizontal rule in the window background colour, one cell per column across the full
/// width. Unlike the top edge, it sets the panel as its background, so the rule sits on the prompt box's own
/// fill. Plain glyphs with colour off.
fn divider(palette: &Palette, cols: usize) -> String {
    let glyphs = DIVIDER.to_string().repeat(cols);
    if !palette.on {
        return glyphs;
    }
    format!(
        "{}{}{glyphs}\x1b[0m",
        palette.panel_bg(),
        foreground(palette, palette.theme.rgb(crate::theme::Slot::Background))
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
