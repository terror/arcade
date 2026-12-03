use super::*;

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Launch {
  pub(crate) cell: I16Vec2,
  pub(crate) flights: Vec<Flight>,
}
