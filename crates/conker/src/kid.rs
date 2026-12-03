use super::*;

#[derive(Component, Debug, Default, PartialEq)]
pub(crate) struct Kid {
  pub(crate) velocity: Vec2,
}

impl Kid {
  const BLINK: f32 = 10.0;

  pub(crate) const RADIUS: f32 = 4.0;

  const SLACK: f32 = 4.0;

  const SPEED: f32 = 90.0;

  const THRUST: f32 = 900.0;

  pub(crate) fn blink(
    kid: Single<&mut Visibility, With<Kid>>,
    round: Res<Round>,
  ) {
    let visibility = if round.hearts > 0
      && (round.guard * Self::BLINK).rem_euclid(2.0) >= 1.0
    {
      Visibility::Hidden
    } else {
      Visibility::Inherited
    };

    kid.into_inner().set_if_neq(visibility);
  }

  pub(crate) fn run(
    controls: Res<Controls>,
    kid: Single<(&mut Kid, &mut Transform)>,
    time: Res<Time>,
  ) {
    let (mut kid, mut transform) = kid.into_inner();

    let delta = time.delta_secs();

    let position = transform.translation.truncate();

    let heading = controls.pointer.map_or(controls.axis, |pointer| {
      let offset = pointer - position;

      if offset.length() > Self::SLACK {
        offset
      } else {
        Vec2::ZERO
      }
    });

    kid.velocity = kid.velocity.move_towards(
      heading.normalize_or_zero() * Self::SPEED,
      Self::THRUST * delta,
    );

    let position =
      (position + kid.velocity * delta).clamp(-Yard::LIMIT, Yard::LIMIT);

    transform.translation = position.extend(transform.translation.z);
  }
}

#[cfg(test)]
mod tests {
  use {super::*, bevy::ecs::system::RunSystemOnce, std::time::Duration};

  #[test]
  fn blink() {
    #[track_caller]
    fn case(guard: f32, hearts: u8, expected: Visibility) {
      let mut world = World::new();

      world.insert_resource(Round {
        guard,
        hearts,
        ..default()
      });

      let kid = world.spawn((Kid::default(), Visibility::Inherited)).id();

      world.run_system_once(Kid::blink).unwrap();

      assert_eq!(world.get::<Visibility>(kid), Some(&expected));
    }

    case(0.0, 3, Visibility::Inherited);
    case(0.15, 2, Visibility::Hidden);
    case(0.25, 2, Visibility::Inherited);
    case(0.15, 0, Visibility::Inherited);
  }

  #[test]
  fn run() {
    #[track_caller]
    fn case(controls: Controls, start: f32, expected: (Vec2, Vec3)) {
      let mut world = World::new();

      let mut time = Time::<()>::default();
      time.advance_by(Duration::from_millis(100));

      world.insert_resource(controls);
      world.insert_resource(time);

      let kid = world
        .spawn((Kid::default(), Transform::from_xyz(start, 0.0, 3.0)))
        .id();

      world.run_system_once(Kid::run).unwrap();

      assert_eq!(
        (
          world.get::<Kid>(kid).unwrap().velocity,
          world.get::<Transform>(kid).unwrap().translation,
        ),
        expected,
      );
    }

    case(
      Controls {
        axis: Vec2::new(-1.0, 0.0),
        ..default()
      },
      5.0,
      (Vec2::new(-90.0, 0.0), Vec3::new(-4.0, 0.0, 3.0)),
    );

    case(
      Controls {
        axis: Vec2::new(1.0, 0.0),
        ..default()
      },
      145.0,
      (Vec2::new(90.0, 0.0), Vec3::new(148.0, 0.0, 3.0)),
    );

    case(
      Controls {
        pointer: Some(Vec2::new(5.0, 40.0)),
        ..default()
      },
      5.0,
      (Vec2::new(0.0, 90.0), Vec3::new(5.0, 9.0, 3.0)),
    );

    case(
      Controls {
        axis: Vec2::new(1.0, 0.0),
        pointer: Some(Vec2::new(7.0, 0.0)),
        ..default()
      },
      5.0,
      (Vec2::ZERO, Vec3::new(5.0, 0.0, 3.0)),
    );
  }
}
