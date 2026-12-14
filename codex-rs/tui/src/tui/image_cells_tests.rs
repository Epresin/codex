#![cfg(test)]
//! Validate terminal dimensions before allocating a preview raster.

use codex_terminal_detection::TerminalName;
use pretty_assertions::assert_eq;

use super::cell_size_for_terminal;
use super::checked_pixels;
use crate::pets::ImageProtocol;

#[test]
fn cell_dimensions_bound_preview_work() {
    assert_eq!(
        checked_pixels(/*width*/ 256, /*height*/ 256),
        Some((256, 256))
    );
    for (width, height) in [(0, 20), (10, 0), (257, 256), (u16::MAX, u16::MAX)] {
        assert_eq!(checked_pixels(width, height), None);
    }
}

#[test]
fn windows_terminal_sixel_uses_virtual_cells_without_querying_pixels() {
    let size = cell_size_for_terminal(ImageProtocol::Sixel, TerminalName::WindowsTerminal, || {
        panic!("Windows Terminal must not use viewport pixels for Sixel");
    });
    assert_eq!(size, Some((10, 20)));
}

#[test]
fn other_protocols_and_terminals_use_measured_cells() {
    for (protocol, terminal) in [
        (ImageProtocol::Kitty, TerminalName::WindowsTerminal),
        (ImageProtocol::Sixel, TerminalName::Unknown),
    ] {
        assert_eq!(
            cell_size_for_terminal(protocol, terminal, || Some((9, 18))),
            Some((9, 18))
        );
        assert_eq!(cell_size_for_terminal(protocol, terminal, || None), None);
    }
}
