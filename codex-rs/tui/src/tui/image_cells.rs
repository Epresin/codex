//! Cell dimensions for terminal image previews.

use codex_terminal_detection::TerminalName;
use codex_terminal_detection::terminal_info;

use crate::pets::ImageProtocol;

type Pixels = (u32, u32);

// Bound preview raster work even if a malformed report advertises enormous cells.
fn checked_pixels(width: u16, height: u16) -> Option<Pixels> {
    let pixels = (u32::from(width), u32::from(height));
    (width > 0 && height > 0 && pixels.0 * pixels.1 <= 65_536).then_some(pixels)
}

pub(crate) fn terminal_cell_size(protocol: ImageProtocol) -> Option<Pixels> {
    cell_size_for_terminal(protocol, terminal_info().name, measured_cell_size)
}

fn cell_size_for_terminal(
    protocol: ImageProtocol,
    terminal: TerminalName,
    query: impl FnOnce() -> Option<Pixels>,
) -> Option<Pixels> {
    // Windows Terminal uses a fixed virtual Sixel grid, independent of font zoom.
    // Match the terminal rather than the OS so this also applies inside WSL.
    if protocol == ImageProtocol::Sixel && terminal == TerminalName::WindowsTerminal {
        Some((10, 20))
    } else {
        query()
    }
}

// Windows supplies only the grid via size(). A Unix PTY (including WSL)
// may supply a grid with a zero pixel width or height.
fn measured_cell_size() -> Option<Pixels> {
    let size = crossterm::terminal::window_size().ok()?;
    checked_pixels(
        size.width.checked_div(size.columns)?,
        size.height.checked_div(size.rows)?,
    )
}

#[cfg(test)]
#[path = "image_cells_tests.rs"]
mod tests;
