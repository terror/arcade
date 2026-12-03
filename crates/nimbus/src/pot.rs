use super::*;

#[derive(Component)]
pub(crate) struct Pot(pub(crate) usize);

impl Pot {
  pub(crate) const Y: i16 = -57;
}
