use super::*;

pub(crate) struct Hud;

impl Hud {
  pub(crate) fn sync(
    ledger: Res<Ledger>,
    memo: Res<Memo>,
    packages: Query<(&Package, &Transform)>,
    signs: Res<Signs>,
    mut status: ResMut<Status>,
  ) {
    let want = packages
      .iter()
      .find(|(package, transform)| package.held(transform.translation.xy()))
      .and_then(|(package, _)| package.goal(*signs))
      .map_or_else(|| "none".into(), |direction| direction.to_string());

    for (key, value) in [
      ("errors", ledger.errors.to_string()),
      ("memos", memo.issued.to_string()),
      ("queue", packages.iter().count().to_string()),
      ("score", ledger.score.to_string()),
      ("sorted", ledger.sorted.to_string()),
      ("stamps", ledger.stamps.to_string()),
      ("streak", ledger.streak.to_string()),
      ("want", want),
    ] {
      if status.get(key) != Some(value.as_str()) {
        status.set(key, value);
      }
    }
  }
}

#[cfg(test)]
mod tests {
  use {super::*, bevy::ecs::system::RunSystemOnce};

  #[test]
  fn sync() {
    #[track_caller]
    fn case(position: Vec2, expected: [&str; 8]) {
      let mut world = World::new();

      world.insert_resource(Ledger {
        errors: 1,
        score: 30,
        sorted: 2,
        stamps: 3,
        streak: 2,
      });

      world.insert_resource(Memo {
        issued: 4,
        ..default()
      });

      world.init_resource::<Signs>();
      world.init_resource::<Status>();

      for (slot, position) in [(0, position), (1, Belt::ENTRY)] {
        world.spawn(
          Package {
            kind: Kind::Ticking,
            shape: Shape::Square,
            slot,
            stamped: false,
          }
          .bundle(&Skin::default(), position),
        );
      }

      world.run_system_once(Hud::sync).unwrap();

      let status = world.resource::<Status>();

      assert_eq!(
        [
          "errors", "memos", "queue", "score", "sorted", "stamps", "streak",
          "want",
        ]
        .map(|key| status.get(key)),
        expected.map(Some),
      );
    }

    case(Belt::ENTRY, ["1", "4", "2", "30", "2", "3", "2", "none"]);
    case(Pelican::BEAK, ["1", "4", "2", "30", "2", "3", "2", "left"]);
  }
}
