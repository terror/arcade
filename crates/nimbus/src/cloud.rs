use super::*;

#[derive(Component)]
pub(crate) struct Cloud;

impl Cloud {
  pub(crate) const DRIP: f32 = 8.0;

  const LIMIT: f32 = 140.0;

  const SPEED: f32 = 120.0;

  pub(crate) const Y: f32 = 62.0;

  pub(crate) fn drift(
    cloud: Single<&mut Transform, With<Cloud>>,
    controls: Res<Controls>,
    time: Res<Time>,
    mut tank: ResMut<Tank>,
  ) {
    let mut transform = cloud.into_inner();

    let step = Self::SPEED * time.delta_secs();

    let current = transform.translation.x;

    let target = controls
      .pointer
      .map_or(current + controls.axis.x * step, |pointer| pointer.x);

    let x = engine::approach(current, target, step, Self::LIMIT);

    tank.still = (x - current).abs() < f32::EPSILON;
    transform.translation.x = x;
  }

  pub(crate) fn face(
    cloud: Single<(&Transform, &mut Canvas), With<Cloud>>,
    skin: Res<Skin>,
    tank: Res<Tank>,
  ) {
    let (transform, mut canvas) = cloud.into_inner();

    let x = transform.translation.x;

    let bitmap =
      skin.cloud(Mood::of(tank.water), tank.drinking(x) || tank.raining(x));

    if canvas.0 != *bitmap {
      canvas.0.clone_from(bitmap);
    }
  }
}

#[cfg(test)]
mod tests {
  use {super::*, bevy::ecs::system::RunSystemOnce, std::time::Duration};

  #[test]
  fn drift() {
    #[track_caller]
    fn case(controls: Controls, start: f32, expected: (f32, bool)) {
      let mut world = World::new();

      let mut time = Time::<()>::default();
      time.advance_by(Duration::from_millis(100));

      world.insert_resource(controls);
      world.insert_resource(time);
      world.init_resource::<Tank>();

      let cloud = world
        .spawn((Cloud, Transform::from_xyz(start, 0.0, 0.0)))
        .id();

      world.run_system_once(Cloud::drift).unwrap();

      assert_eq!(
        (
          world.get::<Transform>(cloud).unwrap().translation.x,
          world.resource::<Tank>().still,
        ),
        expected,
      );
    }

    let axis = |x| Controls {
      axis: Vec2::new(x, 0.0),
      ..default()
    };

    let pointer = |x| Controls {
      pointer: Some(Vec2::new(x, 0.0)),
      ..default()
    };

    case(Controls::default(), 5.0, (5.0, true));
    case(axis(1.0), 5.0, (17.0, false));
    case(axis(-1.0), 5.0, (-7.0, false));
    case(axis(1.0), 140.0, (140.0, true));
    case(pointer(-90.0), 5.0, (-7.0, false));
    case(pointer(9.0), 5.0, (9.0, false));
    case(pointer(5.0), 5.0, (5.0, true));
  }

  #[test]
  fn face() {
    #[track_caller]
    fn case(still: bool, water: f32, x: f32, expected: (Mood, bool)) {
      let mut world = World::new();

      let skin = Skin::new().unwrap();

      let (mood, busy) = expected;

      let expected = skin.cloud(mood, busy).clone();

      world.insert_resource(skin);

      world.insert_resource(Tank {
        still,
        water,
        ..default()
      });

      let cloud = world
        .spawn((
          Cloud,
          Canvas(Bitmap::new(1, 1)),
          Transform::from_xyz(x, 0.0, 0.0),
        ))
        .id();

      world.run_system_once(Cloud::face).unwrap();

      assert_eq!(world.get::<Canvas>(cloud).unwrap().0, expected);
    }

    case(false, 100.0, 0.0, (Mood::Smug, false));
    case(true, 50.0, 0.0, (Mood::Calm, true));
    case(true, 0.0, 0.0, (Mood::Wrung, false));
    case(true, 0.0, -140.0, (Mood::Wrung, true));
    case(true, 100.0, -140.0, (Mood::Smug, false));
  }
}
