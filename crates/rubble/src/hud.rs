use super::*;

#[derive(Clone, Copy, Component)]
pub(crate) enum Hud {
  Level,
  Lives,
  Score,
}

impl Hud {
  pub(crate) fn sync(
    progress: Res<Progress>,
    mut huds: Query<(&Hud, &mut Label)>,
    mut status: ResMut<Status>,
  ) {
    status.set("level", progress.level);
    status.set("lives", progress.lives);
    status.set("score", progress.score);

    for (hud, mut label) in &mut huds {
      label.text = hud.text(*progress);
    }
  }

  pub(crate) fn text(self, progress: Progress) -> String {
    match self {
      Self::Level => format!("LEVEL {:02}", progress.level),
      Self::Lives => format!("BALLS {}", progress.lives),
      Self::Score => format!("SCORE {:05}", progress.score),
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
      level: 2,
      lives: 1,
      score: 30,
    });

    world.init_resource::<Status>();

    let labels = [Hud::Level, Hud::Lives, Hud::Score]
      .map(|hud| world.spawn((hud, Label::new("foo", Ink::Bone, 1))).id());

    world.run_system_once(Hud::sync).unwrap();

    let status = world.resource::<Status>();

    assert_eq!(
      (
        labels.map(|label| world.get::<Label>(label).unwrap().text.as_str()),
        status.get("level"),
        status.get("lives"),
        status.get("score"),
      ),
      (
        ["LEVEL 02", "BALLS 1", "SCORE 00030"],
        Some("2"),
        Some("1"),
        Some("30"),
      ),
    );
  }
}
