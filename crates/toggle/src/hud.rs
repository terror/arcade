use super::*;

pub(crate) struct Hud;

impl Hud {
  pub(crate) fn sync(
    hopper: Res<Hopper>,
    round: Res<Round>,
    mut status: ResMut<Status>,
  ) {
    status.set("chute", hopper.chute);

    status.set(
      "cup",
      round.cup.map_or_else(String::new, |cup| cup.to_string()),
    );

    status.set("drops", round.drops);
    status.set("flips", round.flips);
    status.set("level", round.level());
    status.set("score", round.score);
    status.set("streak", round.streak);
    status.set("strikes", round.strikes);
  }
}

#[cfg(test)]
mod tests {
  use {super::*, bevy::ecs::system::RunSystemOnce};

  #[test]
  fn sync() {
    #[track_caller]
    fn case(cup: Option<u8>, expected: &str) {
      let mut world = World::new();

      world.insert_resource(Round {
        cup,
        drops: 7,
        flips: 21,
        score: 40,
        streak: 2,
        strikes: 1,
      });

      world.init_resource::<Hopper>();
      world.init_resource::<Status>();

      world.run_system_once(Hud::sync).unwrap();

      let status = world.resource::<Status>();

      assert_eq!(
        [
          "chute", "cup", "drops", "flips", "level", "score", "streak",
          "strikes",
        ]
        .map(|key| status.get(key)),
        [
          Some("2"),
          Some(expected),
          Some("7"),
          Some("21"),
          Some("2"),
          Some("40"),
          Some("2"),
          Some("1"),
        ],
      );
    }

    case(None, "");
    case(Some(3), "3");
  }
}
