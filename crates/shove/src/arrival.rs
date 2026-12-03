use super::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Arrival {
  pub(crate) cell: I16Vec2,
  pub(crate) kind: Kind,
}
