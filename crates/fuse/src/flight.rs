use super::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Flight {
  pub(crate) dud: bool,
  pub(crate) heading: Direction,
  pub(crate) to: I16Vec2,
}
