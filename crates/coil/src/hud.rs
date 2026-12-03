use super::*;

#[derive(Clone, Copy, Component)]
pub(crate) enum Hud {
  Length,
  Score,
}

impl Hud {
  pub(crate) fn sync(
    snake: Res<Snake>,
    mut huds: Query<(&Hud, &mut Label)>,
    mut status: ResMut<Status>,
  ) {
    status.set("heading", snake.heading);
    status.set("length", snake.body.len());
    status.set("score", snake.score());

    for (hud, mut label) in &mut huds {
      let text = hud.text(&snake);

      if label.text != text {
        label.text = text;
      }
    }
  }

  pub(crate) fn text(self, snake: &Snake) -> String {
    match self {
      Self::Length => format!("LENGTH {:03}", snake.body.len()),
      Self::Score => format!("SCORE {:05}", snake.score()),
    }
  }
}

#[cfg(test)]
mod tests {
  use {super::*, bevy::ecs::system::RunSystemOnce};

  #[test]
  fn sync() {
    let mut world = World::new();

    let mut snake = Snake::default();
    snake.body.push_back(I16Vec2::ZERO);

    world.insert_resource(snake);
    world.init_resource::<Status>();

    let labels = [Hud::Length, Hud::Score]
      .map(|hud| world.spawn((hud, Label::new("foo", Ink::Bone, 1))).id());

    world.run_system_once(Hud::sync).unwrap();

    let status = world.resource::<Status>();

    assert_eq!(
      (
        labels.map(|label| world.get::<Label>(label).unwrap().text.as_str()),
        status.get("heading"),
        status.get("length"),
        status.get("score"),
      ),
      (
        ["LENGTH 004", "SCORE 00010"],
        Some("right"),
        Some("4"),
        Some("10"),
      ),
    );
  }
}
