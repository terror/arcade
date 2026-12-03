use super::*;

pub(crate) struct Hud;

impl Hud {
  pub(crate) fn sync(
    cursor: Res<Cursor>,
    round: Res<Round>,
    mut status: ResMut<Status>,
  ) {
    let I16Vec2 { x, y } = cursor.0;

    status.set(
      "chain",
      round
        .chain
        .map_or_else(String::new, |chain| chain.to_string()),
    );

    status.set("cursor", format!("{x},{y}"));
    status.set("quota", round.quota);
    status.set("round", round.number);
    status.set("score", round.score);
  }
}

#[cfg(test)]
mod tests {
  use {super::*, bevy::ecs::system::RunSystemOnce};

  #[test]
  fn sync() {
    #[track_caller]
    fn case(chain: Option<u16>, expected: &str) {
      let mut world = World::new();

      world.insert_resource(Round {
        chain,
        number: 4,
        quota: 5,
        score: 60,
      });

      world.init_resource::<Cursor>();
      world.init_resource::<Status>();

      world.run_system_once(Hud::sync).unwrap();

      let status = world.resource::<Status>();

      assert_eq!(
        ["chain", "cursor", "quota", "round", "score"]
          .map(|key| status.get(key)),
        [
          Some(expected),
          Some("3,3"),
          Some("5"),
          Some("4"),
          Some("60")
        ],
      );
    }

    case(None, "");
    case(Some(7), "7");
  }
}
