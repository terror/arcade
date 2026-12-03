use super::*;

#[derive(Component)]
pub(crate) struct Paddle(pub(crate) Side);

impl Paddle {
  const CPU: f32 = 110.0;

  const PLAYER: f32 = 160.0;

  pub(crate) const SIZE: Vec2 = Vec2::new(6.0, 28.0);

  pub(crate) const X: i16 = 144;

  fn approach(current: f32, target: f32, step: f32) -> f32 {
    let limit = Court::EDGE - Self::SIZE.y / 2.0;
    (current + (target - current).clamp(-step, step)).clamp(-limit, limit)
  }

  pub(crate) fn bitmap(side: Side) -> Bitmap {
    let (light, dark) = match side {
      Side::Left => (Ink::Orchid, Ink::Wine),
      Side::Right => (Ink::Bone, Ink::Azure),
    };

    let mut bitmap = Bitmap::new(6, 28);
    bitmap.fill(1, 0, 4, 28, side.ink());
    bitmap.fill(0, 1, 6, 26, side.ink());
    bitmap.fill(1, 2, 1, 22, light);
    bitmap.fill(5, 1, 1, 26, dark);
    bitmap.fill(1, 27, 4, 1, dark);
    bitmap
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
        transform.translation.y = Self::approach(
          transform.translation.y,
          target,
          Self::CPU * time.delta_secs(),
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

        transform.translation.y = Self::approach(current, target, step);
      }
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn approach() {
    #[track_caller]
    fn case(current: f32, target: f32, step: f32, expected: f32) {
      assert_eq!(Paddle::approach(current, target, step), expected);
    }

    case(0.0, 10.0, 2.0, 2.0);
    case(0.0, -10.0, 2.0, -2.0);
    case(0.0, 1.0, 2.0, 1.0);
    case(85.0, 200.0, 2.0, 86.0);
    case(-85.0, -200.0, 2.0, -86.0);
  }
}
