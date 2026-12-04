use super::*;

pub(crate) struct Hud;

impl Hud {
  pub(crate) fn sync(
    drones: Query<(), With<Drone>>,
    progress: Res<Progress>,
    mut status: ResMut<Status>,
  ) {
    status.set("dodged", progress.dodged);
    status.set("drones", drones.iter().count());
    status.set("lives", progress.lives);
    status.set("score", progress.score);
    status.set("wave", progress.wave);
  }
}

#[cfg(test)]
mod tests {
  use {super::*, bevy::ecs::system::RunSystemOnce};

  #[test]
  fn sync() {
    let mut world = World::new();

    world.insert_resource(Progress {
      dodged: 4,
      lives: 1,
      score: 30,
      wave: 2,
    });

    world.spawn(Drone { column: 0, row: 0 });

    world.init_resource::<Status>();

    world.run_system_once(Hud::sync).unwrap();

    let status = world.resource::<Status>();

    assert_eq!(
      ["dodged", "drones", "lives", "score", "wave"].map(|key| status.get(key)),
      [Some("4"), Some("1"), Some("1"), Some("30"), Some("2")],
    );
  }
}
