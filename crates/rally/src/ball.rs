use super::*;

#[derive(Component, Default)]
pub(crate) struct Ball {
  pub(crate) velocity: Vec2,
}

impl Ball {
  const ACCELERATION: f32 = 1.05;

  const ANGLE: f32 = 0.9;

  const EDGE: f32 = 0.5;

  const LIMIT: f32 = 320.0;

  const SIZE: f32 = 6.0;

  const SPEED: f32 = 140.0;

  const SPREAD: f32 = 0.4;

  fn deflect(offset: f32, speed: f32, side: Side) -> Vec2 {
    let angle = offset.clamp(-1.0, 1.0) * Self::ANGLE;
    Vec2::new(-side.sign() * angle.cos(), angle.sin()) * speed
  }

  fn serve(side: Side, roll: f32) -> Vec2 {
    let angle = (roll * 2.0 - 1.0) * Self::SPREAD;
    Vec2::new(side.sign() * angle.cos(), angle.sin()) * Self::SPEED
  }

  pub(crate) fn travel(
    ball: Single<(&mut Ball, &mut Transform), Without<Paddle>>,
    paddles: Query<(&Paddle, &Transform), Without<Ball>>,
    time: Res<Time>,
    mut commands: Commands,
    mut rng: ResMut<Rng>,
    mut score: ResMut<Score>,
    mut serve: ResMut<Serve>,
  ) {
    let (mut ball, mut transform) = ball.into_inner();

    if !serve.timer.is_finished() {
      if serve.timer.tick(time.delta()).just_finished() {
        ball.velocity = Self::serve(serve.side, rng.roll());
        commands.spawn(Sound::Jump);
      }

      return;
    }

    let mut position =
      transform.translation.xy() + ball.velocity * time.delta_secs();

    let limit = Screen::EDGE - Self::SIZE / 2.0;

    if position.y.abs() > limit {
      ball.velocity.y = -position.y.signum() * ball.velocity.y.abs();
      position.y = position.y.signum() * (2.0 * limit - position.y.abs());
      commands.spawn(Sound::Bounce);
    }

    for (paddle, paddle_transform) in &paddles {
      let side = paddle.0;

      let center = paddle_transform.translation.xy();

      let overlapping = Aabb2d::new(position, Vec2::splat(Self::SIZE / 2.0))
        .intersects(&Aabb2d::new(center, Paddle::SIZE / 2.0));

      if overlapping && ball.velocity.x * side.sign() > 0.0 {
        let offset =
          (position.y - center.y) / f32::midpoint(Paddle::SIZE.y, Self::SIZE);

        ball.velocity = Self::deflect(
          offset,
          (ball.velocity.length() * Self::ACCELERATION).min(Self::LIMIT),
          side,
        );

        if side == Side::Left {
          score.returns += 1;

          if offset.abs() >= Self::EDGE {
            score.edges += 1;
          }
        }

        position.x =
          center.x - side.sign() * (Paddle::SIZE.x + Self::SIZE) / 2.0;

        commands.spawn(Sound::Bounce);
      }
    }

    if position.x.abs() > f32::from(Screen::WIDTH / 2) + Self::SIZE {
      let (scorer, sound) = if position.x > 0.0 {
        (Side::Left, Sound::Coin)
      } else {
        (Side::Right, Sound::Hurt)
      };

      commands.spawn(sound);
      score.award(scorer);
      *serve = Serve::new(scorer.opposite());
      ball.velocity = Vec2::ZERO;
      position = Vec2::ZERO;
    }

    transform.translation = position.extend(transform.translation.z);
  }
}

#[cfg(test)]
mod tests {
  use {super::*, bevy::ecs::system::RunSystemOnce, std::time::Duration};

  #[test]
  fn deflect() {
    #[track_caller]
    fn case(offset: f32, side: Side, expected: Vec2) {
      assert_eq!(Ball::deflect(offset, 100.0, side), expected);
    }

    case(0.0, Side::Left, Vec2::new(100.0, 0.0));
    case(0.0, Side::Right, Vec2::new(-100.0, 0.0));
  }

  #[test]
  fn deflect_clamps_offset() {
    assert_eq!(
      Ball::deflect(-9.0, 100.0, Side::Right),
      Ball::deflect(-1.0, 100.0, Side::Right),
    );
  }

  #[test]
  fn serve() {
    #[track_caller]
    fn case(side: Side, roll: f32, expected: Vec2) {
      assert_eq!(Ball::serve(side, roll), expected);
    }

    case(Side::Left, 0.5, Vec2::new(-140.0, 0.0));
    case(Side::Right, 0.5, Vec2::new(140.0, 0.0));
  }

  #[test]
  fn travel() {
    #[track_caller]
    fn case(
      position: Vec2,
      velocity: Vec2,
      expected: (Vec2, Vec2, Score, Vec<Sound>),
    ) {
      let mut world = World::new();

      let mut serve = Serve::new(Side::Left);
      serve.timer.tick(Duration::from_secs(1));

      let mut time = Time::<()>::default();
      time.advance_by(Duration::from_millis(100));

      world.insert_resource(Rng::new(1));
      world.insert_resource(Score::default());
      world.insert_resource(serve);
      world.insert_resource(time);

      world.spawn((Paddle(Side::Left), Transform::from_xyz(-144.0, 0.0, 0.0)));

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
          world.remove_resource::<Score>().unwrap(),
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
        Score::default(),
        Vec::new(),
      ),
    );

    case(
      Vec2::new(0.0, 96.0),
      Vec2::new(0.0, 20.0),
      (
        Vec2::new(0.0, 96.0),
        Vec2::new(0.0, -20.0),
        Score::default(),
        vec![Sound::Bounce],
      ),
    );

    case(
      Vec2::new(-130.0, 0.0),
      Vec2::new(-100.0, 0.0),
      (
        Vec2::new(-138.0, 0.0),
        Vec2::new(104.999_99, 0.0),
        Score {
          returns: 1,
          ..default()
        },
        vec![Sound::Bounce],
      ),
    );

    case(
      Vec2::new(-130.0, 10.0),
      Vec2::new(-100.0, 0.0),
      (
        Vec2::new(-138.0, 10.0),
        Vec2::new(90.625_946, 53.0277),
        Score {
          edges: 1,
          returns: 1,
          ..default()
        },
        vec![Sound::Bounce],
      ),
    );

    case(
      Vec2::new(160.0, 50.0),
      Vec2::new(100.0, 0.0),
      (
        Vec2::ZERO,
        Vec2::ZERO,
        Score {
          left: 1,
          ..default()
        },
        vec![Sound::Coin],
      ),
    );

    case(
      Vec2::new(-160.0, 50.0),
      Vec2::new(-100.0, 0.0),
      (
        Vec2::ZERO,
        Vec2::ZERO,
        Score {
          right: 1,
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
      let mut world = World::new();

      let mut time = Time::<()>::default();
      time.advance_by(Duration::from_millis(elapsed));

      world.insert_resource(Rng::new(1));
      world.insert_resource(Score::default());
      world.insert_resource(Serve::new(Side::Right));
      world.insert_resource(time);

      let ball = world.spawn((Ball::default(), Transform::default())).id();

      world.run_system_once(Ball::travel).unwrap();

      let sounds = world
        .query::<&Sound>()
        .iter(&world)
        .copied()
        .collect::<Vec<Sound>>();

      assert_eq!(
        (
          world.get::<Transform>(ball).unwrap().translation,
          (world.get::<Ball>(ball).unwrap().velocity, sounds),
        ),
        (Vec3::ZERO, expected),
      );
    }

    case(500, (Vec2::ZERO, Vec::new()));
    case(
      1000,
      (
        Ball::serve(Side::Right, Rng::new(1).roll()),
        vec![Sound::Jump],
      ),
    );
  }
}
