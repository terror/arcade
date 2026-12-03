use super::*;

pub(crate) struct Hud;

impl Hud {
  pub(crate) fn sync(round: Res<Round>, mut status: ResMut<Status>) {
    status.set("level", round.level());
    status.set("score", round.score);
  }
}

#[cfg(test)]
mod tests {
  use {super::*, bevy::ecs::system::RunSystemOnce};

  #[test]
  fn sync() {
    let mut world = World::new();

    world.insert_resource(Round {
      chain: 0,
      cleared: 5,
      score: 40,
    });

    world.init_resource::<Status>();

    world.run_system_once(Hud::sync).unwrap();

    let status = world.resource::<Status>();

    assert_eq!(
      ["level", "score"].map(|key| status.get(key)),
      [Some("2"), Some("40")],
    );
  }
}
