use super::*;

#[derive(Component)]
pub(crate) struct Spectator {
  pub(crate) phase: f32,
}

impl Spectator {
  pub(crate) const COUNT: u8 = 16;

  const PITCH: i16 = 20;

  const RATE: f32 = 12.0;

  pub(crate) fn bob(
    chain: Res<Chain>,
    time: Res<Time>,
    mut spectators: Query<(&Spectator, &mut Transform)>,
  ) {
    for (spectator, mut transform) in &mut spectators {
      let hop = (time.elapsed_secs() * Self::RATE + spectator.phase)
        .sin()
        .max(0.0);

      transform.translation.y =
        f32::from(-Screen::BAND) + (chain.cheer() * hop).round();
    }
  }

  pub(crate) fn home(index: u8) -> I16Vec2 {
    I16Vec2::new(
      (i16::from(index) * 2 + 1 - i16::from(Self::COUNT)) * Self::PITCH / 2,
      -Screen::BAND,
    )
  }
}

#[cfg(test)]
mod tests {
  use {
    super::*, bevy::ecs::system::RunSystemOnce, std::f32::consts::FRAC_PI_2,
  };

  #[test]
  fn bob() {
    #[track_caller]
    fn case(fired: usize, phase: f32, expected: f32) {
      let mut world = World::new();

      world.insert_resource(Chain { fired, ..default() });

      world.init_resource::<Time>();

      let spectator = world
        .spawn((Spectator { phase }, Transform::default()))
        .id();

      world.run_system_once(Spectator::bob).unwrap();

      assert_eq!(
        world.get::<Transform>(spectator).unwrap().translation.y,
        expected,
      );
    }

    case(0, FRAC_PI_2, -112.0);
    case(3, FRAC_PI_2, -109.0);
    case(3, 0.0, -112.0);
    case(3, -FRAC_PI_2, -112.0);
    case(30, FRAC_PI_2, -105.0);
  }

  #[test]
  fn home() {
    #[track_caller]
    fn case(index: u8, expected: (i16, i16)) {
      assert_eq!(Spectator::home(index), I16Vec2::new(expected.0, expected.1),);
    }

    case(0, (-150, -112));
    case(15, (150, -112));
  }
}
