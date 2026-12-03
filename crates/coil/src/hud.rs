use super::*;

pub(crate) struct Hud;

impl Hud {
  pub(crate) fn sync(
    snake: Res<Snake>,
    mut commands: Commands,
    mut last: Local<u32>,
    mut status: ResMut<Status>,
  ) {
    let score = snake.score();

    if score > *last {
      commands.spawn(Sound::Chime);
    }

    *last = score;

    status.set("heading", snake.heading);
    status.set("length", snake.body.len());
    status.set("score", score);
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn sync() {
    #[track_caller]
    fn case(length: usize, expected: ([Option<&str>; 3], Vec<Sound>)) {
      let mut world = World::new();

      let mut snake = Snake::default();
      snake.body.resize(length, I16Vec2::ZERO);

      world.insert_resource(snake);

      world.init_resource::<Status>();

      let system = world.register_system(Hud::sync);

      for _ in 0..2 {
        world.run_system(system).unwrap();
      }

      let sounds = world
        .query::<&Sound>()
        .iter(&world)
        .copied()
        .collect::<Vec<Sound>>();

      let status = world.resource::<Status>();

      assert_eq!(
        (
          ["heading", "length", "score"].map(|key| status.get(key)),
          sounds
        ),
        expected,
      );
    }

    case(3, ([Some("right"), Some("3"), Some("0")], Vec::new()));
    case(
      4,
      ([Some("right"), Some("4"), Some("10")], vec![Sound::Chime]),
    );
  }
}
