use super::*;

pub(crate) struct Hud;

impl Hud {
  pub(crate) fn sync(
    cloud: Single<&Transform, With<Cloud>>,
    garden: Res<Garden>,
    round: Res<Round>,
    tank: Res<Tank>,
    mut status: ResMut<Status>,
  ) {
    let gauges =
      Vec3::new(garden.0[2].moisture, tank.water.ceil(), cloud.translation.x)
        .round()
        .as_ivec3();

    let values = [
      ("blooms", round.blooms.to_string()),
      ("dead", garden.dead().to_string()),
      ("moist", gauges.x.to_string()),
      ("score", round.score.to_string()),
      ("streak", round.streak.to_string()),
      ("water", gauges.y.to_string()),
      ("x", gauges.z.to_string()),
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

    let mut garden = Garden::default();

    garden.0[0].alive = false;
    garden.0[2].moisture = 72.4;

    world.insert_resource(garden);

    world.insert_resource(Round {
      blooms: 2,
      score: 180,
      streak: 7,
      ..default()
    });

    world.insert_resource(Tank {
      water: 41.25,
      ..default()
    });

    world.init_resource::<Status>();

    world.spawn((Cloud, Transform::from_xyz(-0.2, 0.0, 0.0)));

    world.run_system_once(Hud::sync).unwrap();

    let status = world.resource::<Status>();

    assert_eq!(
      ["blooms", "dead", "moist", "score", "streak", "water", "x"]
        .map(|key| status.get(key)),
      [
        Some("2"),
        Some("1"),
        Some("72"),
        Some("180"),
        Some("7"),
        Some("42"),
        Some("0"),
      ],
    );
  }
}
