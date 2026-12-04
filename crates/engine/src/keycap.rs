use super::*;

#[derive(Component)]
pub(crate) struct Keycap {
  pub(crate) cap: Cap,
  pub(crate) lit: bool,
}
