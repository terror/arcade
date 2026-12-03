use super::*;

#[derive(Clone, Copy, Resource)]
pub struct Game {
  pub controls: &'static [(&'static str, &'static str)],
  pub cover: fn() -> Result<Bitmap>,
  pub description: &'static str,
  pub name: &'static str,
  pub plugin: fn(&mut App),
  pub slug: &'static str,
}
