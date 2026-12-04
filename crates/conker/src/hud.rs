use super::*;

pub(crate) struct Hud;

impl Hud {
  pub(crate) fn sync(
    kid: Single<&Transform, With<Kid>>,
    nut: Single<&Nut>,
    pests: Query<&Pest>,
    round: Res<Round>,
    mut status: ResMut<Status>,
  ) {
    let alive = |kind: Kind| {
      pests
        .iter()
        .filter(|pest| pest.kind == kind)
        .count()
        .to_string()
    };

    let entries = [
      ("combo", round.combo.to_string()),
      ("cord", round.length().to_string()),
      ("cracked", round.cracked.to_string()),
      ("hearts", round.hearts.to_string()),
      ("husks", alive(Kind::Husk)),
      ("score", round.score.to_string()),
      ("speed", nut.velocity.length().round().to_string()),
      ("wasps", alive(Kind::Wasp)),
      (
        "x",
        kid.translation.truncate().round().as_ivec2().x.to_string(),
      ),
    ];

    for (key, value) in entries {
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
      combo: 2,
      cracked: 3,
      guard: 0.0,
      hearts: 1,
      score: 40,
      squashed: 21,
    });

    world.init_resource::<Status>();

    world.spawn((Kid::default(), Transform::from_xyz(-0.4, 9.0, 3.0)));

    world.spawn(Nut {
      velocity: Vec2::new(30.0, 40.2),
      ..default()
    });

    world.spawn(Pest::new(Kind::Husk));
    world.spawn(Pest::new(Kind::Wasp));
    world.spawn(Pest::new(Kind::Wasp));

    world.run_system_once(Hud::sync).unwrap();

    let status = world.resource::<Status>();

    assert_eq!(
      [
        "combo", "cord", "cracked", "hearts", "husks", "score", "speed",
        "wasps", "x",
      ]
      .map(|key| status.get(key)),
      [
        Some("2"),
        Some("30"),
        Some("3"),
        Some("1"),
        Some("1"),
        Some("40"),
        Some("50"),
        Some("2"),
        Some("0"),
      ],
    );
  }
}
