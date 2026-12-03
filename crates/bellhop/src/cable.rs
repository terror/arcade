use super::*;

#[derive(Component)]
pub(crate) struct Cable;

impl Cable {
  pub(crate) const LAYER: f32 = 1.0;

  pub(crate) const SIZE: Vec2 = Vec2::new(2.0, 1.0);
}
