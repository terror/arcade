use super::*;

pub(crate) struct Hud;

impl Hud {
  pub(crate) fn sync(
    ice: Res<Ice>,
    penguin: Single<(&Body, &Transform), With<Penguin>>,
    round: Res<Round>,
    thaw: Res<Thaw>,
    mut status: ResMut<Status>,
  ) {
    let (body, transform) = *penguin;

    let motion = Vec2::new(body.velocity.length(), transform.translation.x)
      .round()
      .as_ivec2();

    let values = [
      ("bonus", round.bonus().to_string()),
      ("cracked", ice.count(Tile::Cracked).to_string()),
      ("fish", round.fish.to_string()),
      ("holes", ice.holes().to_string()),
      ("score", round.score.to_string()),
      ("speed", motion.x.to_string()),
      ("thaw", thaw.0.remaining_secs().ceil().to_string()),
      ("x", motion.y.to_string()),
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
  use {super::*, bevy::ecs::system::RunSystemOnce};

  #[test]
  fn sync() {
    let mut world = World::new();

    let mut ice = Ice::default();

    for cell in [Sea::START, Sea::START, I16Vec2::ZERO] {
      ice.leave(cell);
    }

    world.insert_resource(ice);
    world.insert_resource(Round { fish: 2, score: 30 });
    world.init_resource::<Status>();
    world.init_resource::<Thaw>();

    world.spawn((
      Penguin::default(),
      Body {
        velocity: Vec2::new(3.0, -4.0),
        ..default()
      },
      Transform::from_xyz(-0.2, 9.0, 0.0),
    ));

    world.run_system_once(Hud::sync).unwrap();

    let status = world.resource::<Status>();

    assert_eq!(
      [
        "bonus", "cracked", "fish", "holes", "score", "speed", "thaw", "x",
      ]
      .map(|key| status.get(key)),
      [
        Some("10"),
        Some("1"),
        Some("2"),
        Some("1"),
        Some("30"),
        Some("5"),
        Some("15"),
        Some("0"),
      ],
    );
  }
}
