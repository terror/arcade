use super::*;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) enum Stage {
  Ask,
  #[default]
  Idle,
  Praise,
  Try,
  Wait,
}

impl Display for Stage {
  fn fmt(&self, f: &mut Formatter) -> fmt::Result {
    write!(f, "{}", format!("{self:?}").to_lowercase())
  }
}
