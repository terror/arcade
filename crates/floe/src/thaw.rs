use super::*;

#[derive(Debug, PartialEq, Resource)]
pub(crate) struct Thaw(pub(crate) Timer);

impl Thaw {
  const BLINK: f32 = 4.0;

  const JOLT: f32 = 2.0;

  const PERIOD: f32 = 15.0;

  const WARNING: f32 = 3.0;

  pub(crate) fn tick(
    time: Res<Time>,
    mut ice: ResMut<Ice>,
    mut shake: ResMut<Shake>,
    mut thaw: ResMut<Thaw>,
  ) {
    if thaw.0.tick(time.delta()).just_finished() {
      ice.melt();
      shake.jolt(Self::JOLT);
      return;
    }

    let remaining = thaw.0.remaining_secs();

    let flash = remaining < Self::WARNING
      && (remaining * Self::BLINK).rem_euclid(2.0) < 1.0;

    if ice.flash != flash {
      ice.flash = flash;
    }
  }
}

impl Default for Thaw {
  fn default() -> Self {
    Self(Timer::from_seconds(Self::PERIOD, TimerMode::Repeating))
  }
}

#[cfg(test)]
mod tests {
  use {super::*, bevy::ecs::system::RunSystemOnce, std::time::Duration};

  #[test]
  fn tick() {
    #[track_caller]
    fn case(elapsed: u64, expected: (bool, i16, usize)) {
      let mut world = World::new();

      let mut time = Time::<()>::default();
      time.advance_by(Duration::from_millis(elapsed));

      world.insert_resource(time);
      world.init_resource::<Ice>();
      world.init_resource::<Shake>();
      world.init_resource::<Thaw>();

      world.run_system_once(Thaw::tick).unwrap();

      let ice = world.resource::<Ice>();

      assert_eq!((ice.flash, ice.ring, ice.tiles.len()), expected);
    }

    case(1000, (false, 0, 273));
    case(12_300, (true, 0, 273));
    case(12_600, (false, 0, 273));
    case(15_000, (false, 1, 209));
  }
}
