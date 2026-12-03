use super::*;

#[derive(Clone, Copy, Component)]
pub(crate) enum Hud {
  Lives,
  Score,
  Wave,
}

impl Hud {
  pub(crate) fn sync(
    drones: Query<(), With<Drone>>,
    progress: Res<Progress>,
    mut huds: Query<(&Hud, &mut Label)>,
    mut status: ResMut<Status>,
  ) {
    status.set("drones", drones.iter().count());
    status.set("lives", progress.lives);
    status.set("score", progress.score);
    status.set("wave", progress.wave);

    for (hud, mut label) in &mut huds {
      label.text = hud.text(*progress);
    }
  }

  pub(crate) fn text(self, progress: Progress) -> String {
    match self {
      Self::Lives => format!("SHIPS {}", progress.lives),
      Self::Score => format!("SCORE {:05}", progress.score),
      Self::Wave => format!("WAVE {:02}", progress.wave),
    }
  }
}

#[cfg(test)]
mod tests {
  use {super::*, bevy::ecs::system::RunSystemOnce};

  #[test]
  fn sync() {
    let mut world = World::new();

    world.insert_resource(Progress {
      lives: 1,
      score: 30,
      wave: 2,
    });

    world.init_resource::<Status>();
    world.spawn(Drone { column: 0, row: 0 });

    let labels = [Hud::Lives, Hud::Score, Hud::Wave]
      .map(|hud| world.spawn((hud, Label::new("foo", Ink::Bone, 1))).id());

    world.run_system_once(Hud::sync).unwrap();

    let status = world.resource::<Status>();

    assert_eq!(
      (
        labels.map(|label| world.get::<Label>(label).unwrap().text.as_str()),
        ["drones", "lives", "score", "wave"].map(|key| status.get(key)),
      ),
      (
        ["SHIPS 1", "SCORE 00030", "WAVE 02"],
        [Some("1"), Some("1"), Some("30"), Some("2")],
      ),
    );
  }
}
