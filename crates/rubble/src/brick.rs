use super::*;

#[derive(Component)]
pub(crate) struct Brick;

impl Brick {
  pub(crate) const COLUMNS: u16 = 13;

  const POINTS: u32 = 10;

  const SIZE: Vec2 = Vec2::new(24.0, 8.0);

  const TOP: i16 = 84;

  pub(crate) fn bitmap(ink: Ink) -> Bitmap {
    Art::brick(24, 8, ink)
  }

  pub(crate) fn position(column: u16, row: u16) -> (i16, i16) {
    (
      (column.cast_signed() * 2 + 1 - Self::COLUMNS.cast_signed()) * 12,
      Self::TOP - 4 - row.cast_signed() * 8,
    )
  }

  pub(crate) fn shatter(
    ball: Single<(&mut Ball, &Transform)>,
    bricks: Query<(Entity, &Transform), With<Brick>>,
    mut commands: Commands,
    mut progress: ResMut<Progress>,
  ) {
    let (mut ball, transform) = ball.into_inner();

    let reach = (Self::SIZE + Vec2::splat(Ball::SIZE)) / 2.0;

    let hit = bricks
      .iter()
      .map(|(entity, brick)| {
        (entity, (transform.translation - brick.translation).xy())
      })
      .filter(|(_, offset)| offset.abs().cmplt(reach).all())
      .min_by(|(_, a), (_, b)| a.length().total_cmp(&b.length()));

    if let Some((entity, offset)) = hit {
      let overlap = reach - offset.abs();

      if overlap.x < overlap.y {
        ball.velocity.x = offset.x.signum() * ball.velocity.x.abs();
      } else {
        ball.velocity.y = offset.y.signum() * ball.velocity.y.abs();
      }

      commands.entity(entity).despawn();
      commands.spawn(Sound::Pop);
      progress.score += Self::POINTS;
    }
  }
}

#[cfg(test)]
mod tests {
  use {super::*, bevy::ecs::system::RunSystemOnce};

  #[test]
  fn position() {
    #[track_caller]
    fn case(column: u16, row: u16, expected: (i16, i16)) {
      assert_eq!(Brick::position(column, row), expected);
    }

    case(0, 0, (-144, 80));
    case(6, 1, (0, 72));
    case(12, 7, (144, 24));
  }

  #[test]
  fn shatter() {
    #[track_caller]
    fn case(
      position: Vec2,
      velocity: Vec2,
      expected: (Vec2, u32, usize, Vec<Sound>),
    ) {
      let mut world = World::new();

      world.init_resource::<Progress>();

      world.spawn((Brick, Transform::default()));
      world.spawn((Brick, Transform::from_xyz(24.0, 0.0, 0.0)));

      let ball = world
        .spawn((
          Ball { velocity },
          Transform::from_translation(position.extend(0.0)),
        ))
        .id();

      world.run_system_once(Brick::shatter).unwrap();

      assert_eq!(
        (
          world.get::<Ball>(ball).unwrap().velocity,
          world.resource::<Progress>().score,
          world.query::<&Brick>().iter(&world).count(),
          world
            .query::<&Sound>()
            .iter(&world)
            .copied()
            .collect::<Vec<Sound>>(),
        ),
        expected,
      );
    }

    case(
      Vec2::new(0.0, -20.0),
      Vec2::new(10.0, 50.0),
      (Vec2::new(10.0, 50.0), 0, 2, Vec::new()),
    );
    case(
      Vec2::new(0.0, -5.0),
      Vec2::new(10.0, 50.0),
      (Vec2::new(10.0, -50.0), 10, 1, vec![Sound::Pop]),
    );
    case(
      Vec2::new(0.0, 5.0),
      Vec2::new(10.0, -50.0),
      (Vec2::new(10.0, 50.0), 10, 1, vec![Sound::Pop]),
    );
    case(
      Vec2::new(-13.0, 0.0),
      Vec2::new(10.0, 50.0),
      (Vec2::new(-10.0, 50.0), 10, 1, vec![Sound::Pop]),
    );
    case(
      Vec2::new(11.0, -5.0),
      Vec2::new(10.0, 50.0),
      (Vec2::new(10.0, -50.0), 10, 1, vec![Sound::Pop]),
    );
  }
}
