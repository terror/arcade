use super::*;

pub(crate) struct Hud;

impl Hud {
  pub(crate) fn sync(
    dog: Single<(&Dog, &Transform)>,
    round: Res<Round>,
    sheep: Query<&Sheep>,
    mut status: ResMut<Status>,
  ) {
    let (dog, transform) = *dog;

    let goats = sheep
      .iter()
      .filter(|sheep| sheep.kind == Kind::Goat && !sheep.mood.loose())
      .count();

    let loose = sheep.iter().filter(|sheep| sheep.mood.loose()).count();

    for (key, value) in [
      ("barks", dog.barks.to_string()),
      ("fails", round.fails.to_string()),
      ("goats", goats.to_string()),
      ("penned", round.penned.to_string()),
      ("round", round.number.to_string()),
      ("roused", dog.roused.to_string()),
      ("score", round.score.to_string()),
      ("sheep", loose.to_string()),
      (
        "x",
        transform
          .translation
          .xy()
          .round()
          .as_i16vec2()
          .x
          .to_string(),
      ),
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

    world.insert_resource(Round {
      fails: 1,
      number: 4,
      penned: 2,
      score: 70,
      ..default()
    });

    world.init_resource::<Status>();

    world.spawn((
      Dog {
        barks: 5,
        roused: 2,
        ..default()
      },
      Transform::from_xyz(-12.6, 0.0, 3.0),
    ));

    for mood in [Mood::Carried, Mood::Grazing, Mood::Penned(0), Mood::Sulking] {
      world.spawn(Sheep {
        mood,
        ..Sheep::new(Kind::Ewe, 9.0)
      });
    }

    world.spawn(Sheep {
      mood: Mood::Penned(1),
      ..Sheep::new(Kind::Goat, 9.0)
    });

    world.run_system_once(Hud::sync).unwrap();

    let status = world.resource::<Status>();

    assert_eq!(
      [
        "barks", "fails", "goats", "penned", "round", "roused", "score",
        "sheep", "x",
      ]
      .map(|key| status.get(key)),
      ["5", "1", "1", "2", "4", "2", "70", "3", "-13"].map(Some),
    );
  }
}
