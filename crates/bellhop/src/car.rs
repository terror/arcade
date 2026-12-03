use super::*;

#[derive(Component)]
pub(crate) struct Car;

impl Car {
  pub(crate) const LAYER: f32 = 2.0;

  pub(crate) const RISE: i16 = 12;

  pub(crate) const SIZE: Vec2 = Vec2::new(40.0, 28.0);
}
