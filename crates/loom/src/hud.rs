use super::*;

pub(crate) struct Hud;

impl Hud {
  pub(crate) fn sync(
    knot: Single<&Knot>,
    shuttles: Query<&Shuttle>,
    tally: Res<Tally>,
    warp: Res<Warp>,
    mut status: ResMut<Status>,
  ) {
    let due = Shuttle::due(shuttles, warp.beat)
      .map_or_else(|| "none".into(), |shuttle| shuttle.key().to_string());

    for (key, value) in [
      ("due", due),
      ("knot", knot.open.to_string()),
      ("lanes", tally.lanes().count().to_string()),
      ("rows", tally.rows.to_string()),
      ("score", tally.score.to_string()),
      ("streak", tally.streak.to_string()),
      ("tangles", tally.tangles.to_string()),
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
    fn case(beat: f32, expected: [&str; 7]) {
      let mut world = World::new();

      world.insert_resource(Tally {
        rows: 9,
        score: 120,
        streak: 4,
        tangles: 2,
      });

      world.insert_resource(Warp { beat, ..default() });
      world.init_resource::<Status>();

      world.spawn(Knot {
        open: true,
        turn: 0.0,
      });

      world.spawn(Shuttle {
        arrival: 3.0,
        lane: Lane::ALL[0],
        reverse: true,
      });

      world.run_system_once(Hud::sync).unwrap();

      let status = world.resource::<Status>();

      assert_eq!(
        ["due", "knot", "lanes", "rows", "score", "streak", "tangles"]
          .map(|key| status.get(key)),
        expected.map(Some),
      );
    }

    case(1.0, ["none", "true", "2", "9", "120", "4", "2"]);
    case(3.0, ["right", "true", "2", "9", "120", "4", "2"]);
  }
}
