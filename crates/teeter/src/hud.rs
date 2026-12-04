use super::*;

pub(crate) struct Hud;

impl Hud {
  pub(crate) fn sync(
    score: Res<Score>,
    tower: Res<Tower>,
    waiter: Single<&Transform, With<Waiter>>,
    mut status: ResMut<Status>,
  ) {
    let gauge = Vec2::new(tower.lean.to_degrees(), waiter.translation.x)
      .round()
      .as_i16vec2();

    for (key, value) in [
      ("lean", gauge.x.to_string()),
      ("saves", tower.saves.to_string()),
      ("score", score.0.to_string()),
      ("stack", tower.dishes.len().to_string()),
      ("x", gauge.y.to_string()),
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
    fn case(lean: f32, x: f32, expected: [Option<&str>; 5]) {
      let mut world = World::new();

      world.insert_resource(Score(40));

      world.insert_resource(Tower {
        lean: lean.to_radians(),
        saves: 2,
        ..default()
      });

      world.init_resource::<Status>();

      world.spawn((Waiter::default(), Transform::from_xyz(x, Waiter::Y, 2.0)));

      world.run_system_once(Hud::sync).unwrap();

      let status = world.resource::<Status>();

      assert_eq!(
        ["lean", "saves", "score", "stack", "x"].map(|key| status.get(key)),
        expected
      );
    }

    case(
      3.0,
      0.0,
      [Some("3"), Some("2"), Some("40"), Some("3"), Some("0")],
    );
    case(
      -12.4,
      -7.6,
      [Some("-12"), Some("2"), Some("40"), Some("3"), Some("-8")],
    );
    case(
      -0.2,
      -0.2,
      [Some("0"), Some("2"), Some("40"), Some("3"), Some("0")],
    );
  }

  #[test]
  fn sync_skips_unchanged_values() {
    let mut world = World::new();

    world.init_resource::<Score>();
    world.init_resource::<Status>();
    world.init_resource::<Tower>();

    world.spawn((Waiter::default(), Transform::from_xyz(0.0, Waiter::Y, 2.0)));

    world.run_system_once(Hud::sync).unwrap();

    world.clear_trackers();
    world.increment_change_tick();

    world.run_system_once(Hud::sync).unwrap();

    assert!(!world.is_resource_changed::<Status>());
  }
}
