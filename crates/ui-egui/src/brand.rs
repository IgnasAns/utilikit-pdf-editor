//! The UtiliKit mark (`assets/utilikit/`, our own artwork, not the upstream brand), drawn from an SVG. The pictures
//! come from the framework's SVG source, which bounds the decode and draws nothing for bytes it cannot read.

use craft::ui::contract::Show as _;
use craft::ui::display::{Picture, PictureSize};

const MARK: &[u8] = include_bytes!("../../../assets/utilikit/utilikit-mark.svg");

/// The square UtiliKit mark at `size`.
pub(crate) fn mark(ui: &mut egui::Ui, size: PictureSize) {
    let _ = Picture::svg("UtiliKit".to_string(), MARK).extent(size).show(ui);
}
