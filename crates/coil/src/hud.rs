use super::*;

pub(crate) struct Hud;

impl Hud {
  pub(crate) fn sync(snake: Res<Snake>, mut status: ResMut<Status>) {
    status.set("heading", snake.heading);
    status.set("length", snake.body.len());
    status.set("score", snake.score());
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

    world.run_system_once(Hud::sync).unwrap();

    let status = world.resource::<Status>();

    assert_eq!(
      ["heading", "length", "score"].map(|key| status.get(key)),
      [Some("right"), Some("4"), Some("10")],
    );
  }
}
