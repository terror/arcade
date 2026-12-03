use super::*;

pub(crate) struct Hud;

impl Hud {
  pub(crate) fn sync(
    clock: Res<Clock>,
    hedge: Res<Hedge>,
    round: Res<Round>,
    mut status: ResMut<Status>,
  ) {
    let values = [
      ("blossoms", hedge.blossoms.len().to_string()),
      ("leaves", hedge.leaves.len().to_string()),
      ("match", hedge.score().to_string()),
      ("round", round.number.to_string()),
      ("score", round.score.to_string()),
      ("snips", round.snips.to_string()),
      ("strikes", round.strikes.to_string()),
      ("time", clock.snail.remaining_secs().ceil().to_string()),
    ];

    for (key, value) in values {
      if status.get(key) != Some(value.as_str()) {
        status.set(key, value);
      }
    }
  }
}

#[cfg(test)]
mod tests {
  use {super::*, bevy::ecs::system::RunSystemOnce, std::time::Duration};

  #[test]
  fn sync() {
    let mut world = World::new();

    let mut clock = Clock::default();

    clock.snail.tick(Duration::from_millis(2500));

    let mut hedge = Hedge::default();

    hedge.blossoms.insert(I16Vec2::new(14, 7));
    hedge.leaves.retain(|cell| cell.y < 17);

    world.insert_resource(Round {
      number: 2,
      score: 30,
      shape: Shape::Square,
      snips: 4,
      strikes: 1,
      verdict: None,
    });

    world.insert_resource(clock);
    world.insert_resource(hedge);
    world.init_resource::<Status>();

    world.run_system_once(Hud::sync).unwrap();

    let status = world.resource::<Status>();

    assert_eq!(
      [
        "blossoms", "leaves", "match", "round", "score", "snips", "strikes",
        "time",
      ]
      .map(|key| status.get(key)),
      [
        Some("1"),
        Some("192"),
        Some("40"),
        Some("2"),
        Some("30"),
        Some("4"),
        Some("1"),
        Some("13"),
      ],
    );
  }
}
