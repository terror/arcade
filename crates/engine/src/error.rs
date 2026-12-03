use super::*;

#[derive(Debug, Snafu)]
#[snafu(context(suffix(false)), visibility(pub(crate)))]
pub enum Error {
  #[snafu(display("canvas `{}` not found", Screen::CANVAS))]
  Canvas,
  #[snafu(display("bitmap is empty"))]
  Empty,
  #[snafu(display("no glyph for character `{character}`"))]
  Glyph { character: char },
  #[snafu(display("failed to publish status `{key}`"))]
  Publish { key: &'static str },
  #[snafu(display("row {row} has width {actual} but expected {expected}"))]
  Ragged {
    actual: usize,
    expected: usize,
    row: usize,
  },
  #[snafu(display("bitmap is too large"))]
  Size,
  #[snafu(display("unknown ink `{character}` at row {row} column {column}"))]
  UnknownInk {
    character: char,
    column: usize,
    row: usize,
  },
}
