use super::*;

#[derive(Component, Default)]
pub(crate) struct Ball {
  pub(crate) velocity: Vec2,
}

impl Ball {
  const ACCELERATION: f32 = 1.03;

  const ANGLE: f32 = 1.0;

  const LIMIT: f32 = 280.0;

  pub(crate) const SIZE: f32 = 6.0;

  const SPEED: f32 = 150.0;

  const SPREAD: f32 = 0.4;

  const STEP: f32 = 15.0;

  fn deflect(offset: f32, speed: f32) -> Vec2 {
    let angle = offset.clamp(-1.0, 1.0) * Self::ANGLE;
    Vec2::new(angle.sin(), angle.cos()) * speed
  }

  fn launch(roll: f32, level: u8) -> Vec2 {
    let angle = (roll * 2.0 - 1.0) * Self::SPREAD;

    let speed = (Self::SPEED + Self::STEP * f32::from(level.saturating_sub(1)))
      .min(Self::LIMIT);

    Vec2::new(angle.sin(), angle.cos()) * speed
  }

  pub(crate) fn rest(paddle: f32) -> Vec2 {
    Vec2::new(
      paddle,
      f32::from(Paddle::Y) + f32::midpoint(Paddle::SIZE.y, Self::SIZE),
    )
  }

  pub(crate) fn travel(
    ball: Single<(&mut Ball, &mut Transform)>,
    paddle: Single<&Transform, (With<Paddle>, Without<Ball>)>,
    time: Res<Time>,
    mut commands: Commands,
    mut progress: ResMut<Progress>,
    mut rng: ResMut<Rng>,
    mut serve: ResMut<Serve>,
  ) {
    let (mut ball, mut transform) = ball.into_inner();

    let paddle = paddle.translation.xy();

    if !serve.0.is_finished() {
      if serve.0.tick(time.delta()).just_finished() {
        ball.velocity = Self::launch(rng.roll(), progress.level);
        commands.spawn(Sound::Jump);
      }

      transform.translation =
        Self::rest(paddle.x).extend(transform.translation.z);

      return;
    }

    let half = Vec2::splat(Self::SIZE / 2.0);

    let mut position =
      transform.translation.xy() + ball.velocity * time.delta_secs();

    let side = Field::WIDTH / 2.0 - half.x;

    if position.x.abs() > side {
      ball.velocity.x = -position.x.signum() * ball.velocity.x.abs();
      position.x = position.x.signum() * (2.0 * side - position.x.abs());
      commands.spawn(Sound::Bounce);
    }

    let top = Screen::EDGE - half.y;

    if position.y > top {
      ball.velocity.y = -ball.velocity.y.abs();
      position.y = 2.0 * top - position.y;
      commands.spawn(Sound::Bounce);
    }

    if Aabb2d::new(position, half)
      .intersects(&Aabb2d::new(paddle, Paddle::SIZE / 2.0))
      && ball.velocity.y < 0.0
    {
      ball.velocity = Self::deflect(
        (position.x - paddle.x) / f32::midpoint(Paddle::SIZE.x, Self::SIZE),
        (ball.velocity.length() * Self::ACCELERATION).min(Self::LIMIT),
      );

      position.y = Self::rest(paddle.x).y;
      progress.returns += 1;
      commands.spawn(Sound::Bounce);
    }

    if position.y < -top {
      progress.lives = progress.lives.saturating_sub(1);
      *serve = Serve::default();
      ball.velocity = Vec2::ZERO;
      position = Self::rest(paddle.x);
      commands.spawn(Sound::Hurt);
    }

    transform.translation = position.extend(transform.translation.z);
  }
}

#[cfg(test)]
mod tests {
  use {super::*, bevy::ecs::system::RunSystemOnce, std::time::Duration};

  fn world(elapsed: u64, serve: u64) -> World {
    let mut world = World::new();

    let mut time = Time::<()>::default();
    time.advance_by(Duration::from_millis(elapsed));

    let mut timer = Serve::default();
    timer.0.tick(Duration::from_millis(serve));

    world.insert_resource(Rng::new(1));
    world.insert_resource(Progress::default());
    world.insert_resource(timer);
    world.insert_resource(time);

    world.spawn((Paddle, Transform::from_xyz(20.0, f32::from(Paddle::Y), 0.0)));

    world
  }

  #[test]
  fn deflect() {
    assert_eq!(
      (Ball::deflect(0.0, 100.0), Ball::deflect(9.0, 100.0)),
      (Vec2::new(0.0, 100.0), Ball::deflect(1.0, 100.0)),
    );
  }

  #[test]
  fn launch() {
    #[track_caller]
    fn case(level: u8, expected: Vec2) {
      assert_eq!(Ball::launch(0.5, level), expected);
    }

    case(1, Vec2::new(0.0, 150.0));
    case(3, Vec2::new(0.0, 180.0));
    case(99, Vec2::new(0.0, 280.0));
  }

  #[test]
  fn travel() {
    #[track_caller]
    fn case(
      position: Vec2,
      velocity: Vec2,
      expected: (Vec2, Vec2, Progress, Vec<Sound>),
    ) {
      let mut world = world(100, 1000);

      let ball = world
        .spawn((
          Ball { velocity },
          Transform::from_translation(position.extend(0.0)),
        ))
        .id();

      world.run_system_once(Ball::travel).unwrap();

      let sounds = world
        .query::<&Sound>()
        .iter(&world)
        .copied()
        .collect::<Vec<Sound>>();

      assert_eq!(
        (
          world.get::<Transform>(ball).unwrap().translation.xy(),
          world.get::<Ball>(ball).unwrap().velocity,
          *world.resource::<Progress>(),
          sounds,
        ),
        expected,
      );
    }

    case(
      Vec2::ZERO,
      Vec2::new(10.0, 20.0),
      (
        Vec2::new(1.0, 2.0),
        Vec2::new(10.0, 20.0),
        Progress::default(),
        Vec::new(),
      ),
    );

    case(
      Vec2::new(150.0, 0.0),
      Vec2::new(50.0, 0.0),
      (
        Vec2::new(151.0, 0.0),
        Vec2::new(-50.0, 0.0),
        Progress::default(),
        vec![Sound::Bounce],
      ),
    );

    case(
      Vec2::new(-150.0, 0.0),
      Vec2::new(-50.0, 0.0),
      (
        Vec2::new(-151.0, 0.0),
        Vec2::new(50.0, 0.0),
        Progress::default(),
        vec![Sound::Bounce],
      ),
    );

    case(
      Vec2::new(100.0, 96.0),
      Vec2::new(0.0, 20.0),
      (
        Vec2::new(100.0, 96.0),
        Vec2::new(0.0, -20.0),
        Progress::default(),
        vec![Sound::Bounce],
      ),
    );

    case(
      Vec2::new(20.0, -75.0),
      Vec2::new(0.0, -100.0),
      (
        Vec2::new(20.0, -82.0),
        Vec2::new(0.0, 103.0),
        Progress {
          returns: 1,
          ..default()
        },
        vec![Sound::Bounce],
      ),
    );

    case(
      Vec2::new(100.0, -95.0),
      Vec2::new(0.0, -50.0),
      (
        Vec2::new(20.0, -82.0),
        Vec2::ZERO,
        Progress {
          lives: 2,
          ..default()
        },
        vec![Sound::Hurt],
      ),
    );
  }

  #[test]
  fn travel_waits_for_serve() {
    #[track_caller]
    fn case(elapsed: u64, expected: (Vec2, Vec<Sound>)) {
      let mut world = world(elapsed, 0);

      let ball = world.spawn((Ball::default(), Transform::default())).id();

      world.run_system_once(Ball::travel).unwrap();

      let sounds = world
        .query::<&Sound>()
        .iter(&world)
        .copied()
        .collect::<Vec<Sound>>();

      assert_eq!(
        (
          world.get::<Transform>(ball).unwrap().translation.xy(),
          (world.get::<Ball>(ball).unwrap().velocity, sounds),
        ),
        (Vec2::new(20.0, -82.0), expected),
      );
    }

    case(500, (Vec2::ZERO, Vec::new()));
    case(
      1000,
      (Ball::launch(Rng::new(1).roll(), 1), vec![Sound::Jump]),
    );
  }
}
