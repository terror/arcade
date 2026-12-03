use super::*;

#[derive(Serialize)]
pub(crate) struct Entry {
  controls: Vec<Control>,
  cover: String,
  description: &'static str,
  lessons: Vec<Step>,
  name: &'static str,
  slug: &'static str,
}

impl From<&Game> for Entry {
  fn from(game: &Game) -> Self {
    Self {
      controls: game
        .controls
        .iter()
        .map(|(input, action)| Control { action, input })
        .collect(),
      cover: format!("/covers/{}.png", game.slug),
      description: game.description,
      lessons: game
        .lessons
        .iter()
        .map(|lesson| Step {
          goal: lesson.goal.key(),
          text: lesson.text,
        })
        .collect(),
      name: game.name,
      slug: game.slug,
    }
  }
}
