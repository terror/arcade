use super::*;

pub(crate) struct Hud;

impl Hud {
  pub(crate) fn sync(raft: Res<Raft>, mut status: ResMut<Status>) {
    status.set("afloat", raft.afloat());
    status.set("brink", raft.brink());
    status.set("critters", raft.critters.len());
    status.set("frog", format!("{},{}", raft.frog.x, raft.frog.y));
    status.set("moves", raft.beats);
    status.set("score", raft.score);
    status.set("shoved", raft.shoved);
    status.set("splashed", raft.splashed);
  }
}

#[cfg(test)]
mod tests {
  use {super::*, bevy::ecs::system::RunSystemOnce};

  #[test]
  fn sync() {
    let mut world = World::new();

    world.insert_resource(Raft {
      beats: 7,
      score: 30,
      shoved: 5,
      splashed: 2,
      ..default()
    });

    world.init_resource::<Status>();

    world.run_system_once(Hud::sync).unwrap();

    let status = world.resource::<Status>();

    assert_eq!(
      [
        "afloat", "brink", "critters", "frog", "moves", "score", "shoved",
        "splashed",
      ]
      .map(|key| status.get(key)),
      [
        Some("true"),
        Some("false"),
        Some("1"),
        Some("4,4"),
        Some("7"),
        Some("30"),
        Some("5"),
        Some("2"),
      ],
    );
  }
}
