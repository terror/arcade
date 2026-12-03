use super::*;

#[derive(Debug, PartialEq, Resource)]
pub(crate) struct Berry(pub(crate) I16Vec2);

impl Default for Berry {
  fn default() -> Self {
    Self(Pit::START + Direction::Right.vector() * 6)
  }
}
