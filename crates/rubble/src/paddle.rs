use super::*;

#[derive(Component)]
pub(crate) struct Paddle;

impl Paddle {
  const LIMIT: f32 = (Field::WIDTH - Self::SIZE.x) / 2.0;

  pub(crate) const SIZE: Vec2 = Vec2::new(32.0, 6.0);

  const SPEED: f32 = 220.0;

  pub(crate) const Y: i16 = -88;

  pub(crate) fn bitmap() -> Bitmap {
    Art::bar(32, 6, Ink::Cherry)
  }

  pub(crate) fn player(
    controls: Res<Controls>,
    paddle: Single<&mut Transform, With<Paddle>>,
    time: Res<Time>,
  ) {
    let mut transform = paddle.into_inner();

    let step = Self::SPEED * time.delta_secs();

    let current = transform.translation.x;

    let target = controls
      .pointer
      .map_or(current + controls.axis.x * step, |pointer| pointer.x);

    transform.translation.x =
      engine::approach(current, target, step, Self::LIMIT);
  }
}

#[cfg(test)]
mod tests {
  use {super::*, bevy::ecs::system::RunSystemOnce, std::time::Duration};

  #[test]
  fn player() {
    #[track_caller]
    fn case(controls: Controls, expected: f32) {
      let mut world = World::new();

      let mut time = Time::<()>::default();
      time.advance_by(Duration::from_millis(100));

      world.insert_resource(controls);
      world.insert_resource(time);

      let paddle = world.spawn((Paddle, Transform::default())).id();

      world.run_system_once(Paddle::player).unwrap();

      assert_eq!(
        world.get::<Transform>(paddle).unwrap().translation.x,
        expected,
      );
    }

    case(
      Controls {
        axis: Vec2::new(-1.0, 0.0),
        ..default()
      },
      -22.0,
    );

    case(
      Controls {
        pointer: Some(Vec2::new(10.0, 0.0)),
        ..default()
      },
      10.0,
    );
  }
}
