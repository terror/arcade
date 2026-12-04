use super::*;

#[derive(Component)]
#[require(Transient)]
pub(crate) struct Bomb;

impl Bomb {
  const HASTE: f32 = 8.0;

  const LIMIT: f32 = 160.0;

  pub(crate) const SIZE: Vec2 = Vec2::new(2.0, 6.0);

  const SPEED: f32 = 90.0;

  pub(crate) fn fall(
    ship: Single<&Transform, (With<Ship>, Without<Bomb>)>,
    time: Res<Time>,
    mut bombs: Query<(Entity, &mut Transform, Has<Spot>), With<Bomb>>,
    mut commands: Commands,
    mut progress: ResMut<Progress>,
  ) {
    let reach = Self::reach();

    let speed = (Self::SPEED + Self::HASTE * progress.stage()).min(Self::LIMIT);

    let mut hit = false;

    for (_, mut transform, _) in &mut bombs {
      transform.translation.y -= speed * time.delta_secs();

      hit |= (transform.translation - ship.translation)
        .xy()
        .abs()
        .cmplt(reach)
        .all();
    }

    if hit {
      progress.lives = progress.lives.saturating_sub(1);
      commands.spawn(Sound::Hurt);
    }

    for (bomb, transform, aimed) in &bombs {
      let gone = transform.translation.y < -Screen::EDGE;

      if hit || gone {
        commands.entity(bomb).despawn();
      }

      if aimed && gone && !hit {
        progress.dodged += 1;
      }
    }
  }

  pub(crate) fn reach() -> Vec2 {
    (Ship::SIZE + Self::SIZE) / 2.0
  }
}

#[cfg(test)]
mod tests {
  use {super::*, bevy::ecs::system::RunSystemOnce, std::time::Duration};

  #[test]
  fn fall() {
    #[track_caller]
    fn case(
      wave: u8,
      aimed: bool,
      bombs: &[(f32, f32)],
      expected: (Vec<f32>, u8, u32, Vec<Sound>),
    ) {
      let mut world = World::new();

      let mut time = Time::<()>::default();
      time.advance_by(Duration::from_millis(100));

      world.insert_resource(Progress { wave, ..default() });
      world.insert_resource(time);
      world.spawn((Ship, Transform::from_xyz(0.0, -90.0, 2.0)));

      for (x, y) in bombs {
        let mut bomb = world.spawn((Bomb, Transform::from_xyz(*x, *y, 0.0)));

        if aimed {
          bomb.insert(Spot("foo"));
        }
      }

      world.run_system_once(Bomb::fall).unwrap();

      assert_eq!(
        (
          world
            .query_filtered::<&Transform, With<Bomb>>()
            .iter(&world)
            .map(|transform| transform.translation.y)
            .collect::<Vec<f32>>(),
          world.resource::<Progress>().lives,
          world.resource::<Progress>().dodged,
          world
            .query::<&Sound>()
            .iter(&world)
            .copied()
            .collect::<Vec<Sound>>(),
        ),
        expected,
      );
    }

    case(1, false, &[(0.0, 0.0)], (vec![-9.0], 3, 0, Vec::new()));
    case(3, false, &[(0.0, 0.0)], (vec![-10.6], 3, 0, Vec::new()));
    case(1, false, &[(20.0, -95.0)], (vec![], 3, 0, Vec::new()));
    case(1, true, &[(20.0, -95.0)], (vec![], 3, 1, Vec::new()));
    case(
      1,
      false,
      &[(7.0, -75.0), (50.0, 0.0)],
      (vec![], 2, 0, vec![Sound::Hurt]),
    );
    case(
      1,
      true,
      &[(7.0, -75.0), (50.0, -95.0)],
      (vec![], 2, 0, vec![Sound::Hurt]),
    );
    case(1, false, &[(9.0, -75.0)], (vec![-84.0], 3, 0, Vec::new()));
  }
}
