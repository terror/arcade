use super::*;

#[derive(Clone, Copy, Component)]
pub(crate) enum Hud {
  Level,
  Score,
}

impl Hud {
  pub(crate) fn sync(
    round: Res<Round>,
    mut huds: Query<(&Hud, &mut Label)>,
    mut status: ResMut<Status>,
  ) {
    status.set("level", round.level());
    status.set("score", round.score);

    for (hud, mut label) in &mut huds {
      let text = hud.text(*round);

      if label.text != text {
        label.text = text;
      }
    }
  }

  pub(crate) fn text(self, round: Round) -> String {
    match self {
      Self::Level => format!("LEVEL {:02}", round.level()),
      Self::Score => format!("SCORE {:05}", round.score),
    }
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

    let labels = [Hud::Level, Hud::Score]
      .map(|hud| world.spawn((hud, Label::new("foo", Ink::Bone, 1))).id());

    world.run_system_once(Hud::sync).unwrap();

    let status = world.resource::<Status>();

    assert_eq!(
      (
        labels.map(|label| world.get::<Label>(label).unwrap().text.as_str()),
        status.get("level"),
        status.get("score"),
      ),
      (["LEVEL 02", "SCORE 00040"], Some("2"), Some("40")),
    );
  }
}
