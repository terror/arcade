use super::*;

#[derive(Clone, Copy, Debug, Default, PartialEq, Resource)]
pub(crate) struct Ledger {
  pub(crate) errors: u8,
  pub(crate) score: u32,
  pub(crate) sorted: u32,
  pub(crate) stamps: u32,
  pub(crate) streak: u32,
}

impl Ledger {
  const FEATHERS: u8 = 8;

  const JOLT: f32 = 3.0;

  const LIMIT: u8 = 3;

  const PEAK: u32 = 5;

  const RUN: u32 = 5;

  pub(crate) fn botch(&mut self) {
    self.errors = self.errors.saturating_add(1).min(Self::LIMIT);
    self.streak = 0;
  }

  pub(crate) fn file(&mut self, points: u32) {
    self.score += points * self.multiplier();
    self.sorted += 1;
    self.streak += 1;
  }

  pub(crate) fn fluster(
    ledger: Res<Ledger>,
    mut commands: Commands,
    mut seen: Local<u8>,
    mut shake: ResMut<Shake>,
  ) {
    if ledger.errors > *seen {
      shake.jolt(Self::JOLT);
      Burst::spawn(&mut commands, Pelican::HOME, Ink::Bone, Self::FEATHERS);
    }

    *seen = ledger.errors;
  }

  pub(crate) fn judge(
    ledger: Res<Ledger>,
    packages: Query<(), With<Package>>,
    mut next: ResMut<NextState<Phase>>,
    mut outcome: ResMut<Outcome>,
  ) {
    if ledger.errors >= Self::LIMIT || packages.iter().count() >= Belt::LIMIT {
      outcome.0 = "SACKED".into();
      next.set(Phase::Over);
    }
  }

  fn multiplier(self) -> u32 {
    (self.streak / Self::RUN + 1).min(Self::PEAK)
  }
}

#[cfg(test)]
mod tests {
  use {super::*, bevy::ecs::system::RunSystemOnce, engine::Lifetime};

  #[test]
  fn fluster() {
    #[track_caller]
    fn case(errors: u8, expected: usize) {
      let mut world = World::new();

      world.insert_resource(Ledger {
        errors,
        ..default()
      });

      world.init_resource::<Shake>();

      world.run_system_once(Ledger::fluster).unwrap();

      assert_eq!(world.query::<&Lifetime>().iter(&world).count(), expected);
    }

    case(0, 0);
    case(1, 8);
  }

  #[test]
  fn judge() {
    #[track_caller]
    fn case(errors: u8, queue: u8, expected: (&str, bool)) {
      let mut world = World::new();

      world.insert_resource(Ledger {
        errors,
        ..default()
      });

      world.init_resource::<NextState<Phase>>();
      world.init_resource::<Outcome>();

      for slot in 0..queue {
        world.spawn(Package {
          kind: Kind::Plain,
          shape: Shape::Circle,
          slot,
          stamped: false,
        });
      }

      world.run_system_once(Ledger::judge).unwrap();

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

    case(2, 5, ("", false));
    case(3, 0, ("SACKED", true));
    case(0, 6, ("SACKED", true));
  }

  #[test]
  fn scoring() {
    let mut ledger = Ledger {
      streak: 4,
      ..default()
    };

    let mut steps = Vec::new();

    for points in [Some(10), Some(20), None, None, None, None] {
      match points {
        Some(points) => ledger.file(points),
        None => ledger.botch(),
      }

      steps.push((ledger.errors, ledger.score, ledger.sorted, ledger.streak));
    }

    let peak = Ledger {
      streak: 99,
      ..default()
    };

    assert_eq!(
      (steps, peak.multiplier()),
      (
        vec![
          (0, 10, 1, 5),
          (0, 50, 2, 6),
          (1, 50, 2, 0),
          (2, 50, 2, 0),
          (3, 50, 2, 0),
          (3, 50, 2, 0),
        ],
        5,
      ),
    );
  }
}
