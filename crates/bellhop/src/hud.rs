use super::*;

pub(crate) struct Hud;

impl Hud {
  pub(crate) fn sync(
    guests: Query<&Guest>,
    lift: Res<Lift>,
    tally: Res<Tally>,
    mut status: ResMut<Status>,
  ) {
    let riding = guests.iter().filter(|guest| guest.place.riding()).count();

    let waiting = guests.iter().count() - riding;

    for (key, value) in [
      ("delivered", tally.delivered.to_string()),
      ("floor", lift.floor.to_string()),
      ("goal", lift.goal.to_string()),
      ("rescued", tally.rescued.to_string()),
      ("riding", riding.to_string()),
      ("score", tally.score.to_string()),
      ("stormed", tally.stormed.to_string()),
      ("waiting", waiting.to_string()),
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
    let mut world = World::new();

    world.insert_resource(Lift {
      floor: 4,
      goal: 5,
      ..default()
    });

    world.insert_resource(Tally {
      delivered: 2,
      rescued: 3,
      score: 30,
      stormed: 1,
    });

    world.init_resource::<Status>();

    for place in [Place::Car(0), Place::Landing(2), Place::Landing(3)] {
      world.spawn(Guest {
        goal: 1,
        kind: Kind::Imp,
        mood: 1.0,
        place,
        ticket: 0,
      });
    }

    world.run_system_once(Hud::sync).unwrap();

    let status = world.resource::<Status>();

    assert_eq!(
      [
        "delivered",
        "floor",
        "goal",
        "rescued",
        "riding",
        "score",
        "stormed",
        "waiting",
      ]
      .map(|key| status.get(key)),
      [
        Some("2"),
        Some("4"),
        Some("5"),
        Some("3"),
        Some("1"),
        Some("30"),
        Some("1"),
        Some("2"),
      ],
    );
  }
}
