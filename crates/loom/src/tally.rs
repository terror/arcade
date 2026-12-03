use super::*;

#[derive(Clone, Copy, Debug, Default, PartialEq, Resource)]
pub(crate) struct Tally {
  pub(crate) rows: u32,
  pub(crate) score: u32,
  pub(crate) streak: u32,
  pub(crate) tangles: u8,
}

impl Tally {
  const BONUS: u32 = 50;

  const JOIN: u32 = 8;

  const JOLT: f32 = 3.0;

  const LIMIT: u8 = 3;

  const ONSET: f32 = 0.1;

  const PEAK: u32 = 5;

  const POINTS: u32 = 10;

  const QUICKEN: f32 = 0.008;

  const RUN: u32 = 4;

  const RUSH: f32 = 2.4;

  const SLIP: f32 = 0.35;

  const SPARKS: u8 = 6;

  const TEMPO: f32 = 1.5;

  const TWINE: f32 = 0.004;

  const TWIST: u32 = 32;

  pub(crate) fn fray(
    tally: Res<Tally>,
    mut commands: Commands,
    mut seen: Local<u8>,
    mut shake: ResMut<Shake>,
  ) {
    if tally.tangles > *seen {
      shake.jolt(Self::JOLT);
      commands.spawn(Sound::Hurt);
      Burst::spawn(&mut commands, Bench::CENTER, Ink::Mist, Self::SPARKS);
    }

    *seen = tally.tangles;
  }

  pub(crate) fn judge(
    tally: Res<Tally>,
    mut next: ResMut<NextState<Phase>>,
    mut outcome: ResMut<Outcome>,
  ) {
    if tally.tangles >= Self::LIMIT {
      outcome.0 = "TANGLED".into();
      next.set(Phase::Over);
    }
  }

  pub(crate) fn lanes(self) -> impl Iterator<Item = Lane> {
    Lane::ALL.into_iter().take(
      usize::try_from(self.rows / Self::JOIN)
        .unwrap_or(usize::MAX)
        .saturating_add(1),
    )
  }

  fn multiplier(self) -> u32 {
    (self.streak / Self::RUN + 1).min(Self::PEAK)
  }

  pub(crate) fn tangle(&mut self) {
    self.streak = 0;
    self.tangles = self.tangles.saturating_add(1).min(Self::LIMIT);
  }

  pub(crate) fn tempo(self) -> f32 {
    u16::try_from(self.rows).map_or(Self::RUSH, |rows| {
      (Self::TEMPO + Self::QUICKEN * f32::from(rows)).min(Self::RUSH)
    })
  }

  pub(crate) fn twist(self) -> f32 {
    self.rows.checked_sub(Self::TWIST).map_or(0.0, |rows| {
      u16::try_from(rows).map_or(Self::SLIP, |rows| {
        (Self::ONSET + Self::TWINE * f32::from(rows)).min(Self::SLIP)
      })
    })
  }

  pub(crate) fn untie(&mut self) {
    self.score += Self::BONUS * self.multiplier();
    self.tangles = self.tangles.saturating_sub(1);
  }

  pub(crate) fn weave(&mut self) {
    self.score += Self::POINTS * self.multiplier();
    self.rows += 1;
    self.streak += 1;
  }
}

#[cfg(test)]
mod tests {
  use {super::*, bevy::ecs::system::RunSystemOnce, engine::Lifetime};

  #[test]
  fn fray() {
    #[track_caller]
    fn case(tangles: u8, expected: (usize, &[Sound])) {
      let mut world = World::new();

      world.insert_resource(Tally {
        tangles,
        ..default()
      });

      world.init_resource::<Shake>();

      world.run_system_once(Tally::fray).unwrap();

      let sounds = world
        .query::<&Sound>()
        .iter(&world)
        .copied()
        .collect::<Vec<Sound>>();

      assert_eq!(
        (
          world.query::<&Lifetime>().iter(&world).count(),
          sounds.as_slice(),
        ),
        expected,
      );
    }

    case(0, (0, &[]));
    case(1, (6, &[Sound::Hurt]));
  }

  #[test]
  fn judge() {
    #[track_caller]
    fn case(tangles: u8, expected: (&str, bool)) {
      let mut world = World::new();

      world.insert_resource(Tally {
        tangles,
        ..default()
      });

      world.init_resource::<NextState<Phase>>();
      world.init_resource::<Outcome>();

      world.run_system_once(Tally::judge).unwrap();

      assert_eq!(
        (
          world.resource::<Outcome>().0.as_str(),
          matches!(
            world.resource::<NextState<Phase>>(),
            NextState::Pending(Phase::Over),
          ),
        ),
        expected,
      );
    }

    case(2, ("", false));
    case(3, ("TANGLED", true));
  }

  #[test]
  fn pacing() {
    #[track_caller]
    fn case(rows: u32, expected: (usize, f32, f32)) {
      let tally = Tally { rows, ..default() };

      assert_eq!(
        (tally.lanes().count(), tally.tempo(), tally.twist()),
        expected,
      );
    }

    case(0, (1, 1.5, 0.0));
    case(8, (2, 1.564, 0.0));
    case(31, (4, 1.748, 0.0));
    case(32, (4, 1.756, 0.1));
    case(9999, (4, 2.4, 0.35));
    case(99999, (4, 2.4, 0.35));
  }

  #[test]
  fn scoring() {
    let mut tally = Tally {
      streak: 7,
      ..default()
    };

    let mut steps = Vec::new();

    for step in [Tally::weave, Tally::weave, Tally::tangle, Tally::untie] {
      step(&mut tally);
      steps.push((tally.rows, tally.score, tally.streak, tally.tangles));
    }

    for _ in 0..4 {
      tally.tangle();
    }

    assert_eq!(
      (steps, tally.tangles),
      (
        vec![(1, 20, 8, 0), (2, 50, 9, 0), (2, 50, 0, 1), (2, 100, 0, 0)],
        3,
      ),
    );
  }
}
