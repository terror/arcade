use super::*;

pub(crate) struct Hud;

impl Hud {
  pub(crate) fn sync(progress: Res<Progress>, mut status: ResMut<Status>) {
    status.set("level", progress.level);
    status.set("lives", progress.lives);
    status.set("returns", progress.returns);
    status.set("score", progress.score);
  }
}

#[cfg(test)]
mod tests {
  use {super::*, bevy::ecs::system::RunSystemOnce};

  #[test]
  fn sync() {
    let mut world = World::new();

    world.insert_resource(Progress {
      level: 2,
      lives: 1,
      returns: 4,
      score: 30,
    });

    world.init_resource::<Status>();

    world.run_system_once(Hud::sync).unwrap();

    let status = world.resource::<Status>();

    assert_eq!(
      ["level", "lives", "returns", "score"].map(|key| status.get(key)),
      [Some("2"), Some("1"), Some("4"), Some("30")],
    );
  }
}
