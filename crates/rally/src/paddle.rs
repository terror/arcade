use super::*;

#[derive(Component)]
pub(crate) struct Paddle(pub(crate) Side);

impl Paddle {
  const CPU: f32 = 110.0;

  const LIMIT: f32 = Screen::EDGE - Self::SIZE.y / 2.0;

  const PLAYER: f32 = 160.0;

  pub(crate) const SIZE: Vec2 = Vec2::new(6.0, 28.0);

  pub(crate) const X: i16 = 144;

  pub(crate) fn bitmap(side: Side) -> Bitmap {
    Art::bar(6, 28, side.ink())
  }

  pub(crate) fn cpu(
    ball: Single<(&Ball, &Transform), Without<Paddle>>,
    time: Res<Time>,
    mut paddles: Query<(&Paddle, &mut Transform)>,
  ) {
    let (ball, ball_transform) = *ball;

    let target = if ball.velocity.x > 0.0 {
      ball_transform.translation.y
    } else {
      0.0
    };

    for (paddle, mut transform) in &mut paddles {
      if paddle.0 == Side::Right {
        transform.translation.y = engine::approach(
          transform.translation.y,
          target,
          Self::CPU * time.delta_secs(),
          Self::LIMIT,
        );
      }
    }
  }

  pub(crate) fn player(
    controls: Res<Controls>,
    time: Res<Time>,
    mut paddles: Query<(&Paddle, &mut Transform)>,
  ) {
    let step = Self::PLAYER * time.delta_secs();

    for (paddle, mut transform) in &mut paddles {
      if paddle.0 == Side::Left {
        let current = transform.translation.y;

        let target = controls
          .pointer
          .map_or(current + controls.axis.y * step, |pointer| pointer.y);

        transform.translation.y =
          engine::approach(current, target, step, Self::LIMIT);
      }
    }
  }
}
