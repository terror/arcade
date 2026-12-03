use super::*;

#[derive(Clone, Copy, Debug, Resource)]
pub struct Game {
  pub controls: &'static [(&'static str, &'static str)],
  pub cover: fn() -> Result<Bitmap>,
  pub description: &'static str,
  pub lessons: &'static [Lesson],
  pub name: &'static str,
  pub plugin: fn(&mut App),
  pub slug: &'static str,
}
