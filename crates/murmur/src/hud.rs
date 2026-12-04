use super::*;

pub(crate) struct Hud;

impl Hud {
  pub(crate) fn sync(
    flock: Query<(), With<Starling>>,
    leader: Single<&Transform, With<Leader>>,
    round: Res<Round>,
    scatter: Res<Scatter>,
    mut status: ResMut<Status>,
  ) {
    for (key, value) in [
      ("flock", flock.iter().count().to_string()),
      ("recruits", round.recruits.to_string()),
      ("scatters", scatter.bursts.to_string()),
      ("score", round.score.to_string()),
      ("stage", round.stage().number().to_string()),
      ("time", round.remaining().to_string()),
      (
        "x",
        leader.translation.xy().round().as_ivec2().x.to_string(),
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
      elapsed: Duration::from_secs(60),
      recruits: 2,
      score: 30,
      sorties: 0,
    });

    world.insert_resource(Scatter {
      bursts: 3,
      ..default()
    });

    world.spawn(Starling);
    world.spawn((Leader, Transform::from_xyz(-12.6, 0.0, 0.0)));

    world.init_resource::<Status>();

    world.run_system_once(Hud::sync).unwrap();

    let status = world.resource::<Status>();

    assert_eq!(
      [
        "flock", "recruits", "scatters", "score", "stage", "time", "x"
      ]
      .map(|key| status.get(key)),
      [
        Some("1"),
        Some("2"),
        Some("3"),
        Some("30"),
        Some("2"),
        Some("90"),
        Some("-13"),
      ],
    );
  }
}
