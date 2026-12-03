use super::*;

#[derive(Clone, Copy, Debug, Default, PartialEq, Resource)]
pub(crate) struct Round {
  pub(crate) elapsed: Duration,
  pub(crate) recruits: u32,
  pub(crate) score: u32,
  pub(crate) sorties: u32,
}

impl Round {
  const LENGTH: u64 = Stage::LENGTH * 3;

  pub(crate) fn judge(
    flock: Query<(), With<Starling>>,
    round: Res<Round>,
    mut next: ResMut<NextState<Phase>>,
    mut outcome: ResMut<Outcome>,
  ) {
    if matches!(*next, NextState::Pending(_)) {
      return;
    }

    let verdict = if flock.is_empty() {
      "GAME OVER"
    } else if round.remaining() == 0 {
      "ROOST"
    } else {
      return;
    };

    outcome.0 = verdict.into();
    next.set(Phase::Over);
  }

  pub(crate) fn remaining(self) -> u64 {
    Self::LENGTH.saturating_sub(self.elapsed.as_secs())
  }

  pub(crate) fn stage(self) -> Stage {
    Stage::at(self.elapsed)
  }

  pub(crate) fn tick(
    flock: Query<(), With<Starling>>,
    time: Res<Time>,
    mut clock: ResMut<Clock>,
    mut commands: Commands,
    mut round: ResMut<Round>,
  ) {
    let stage = round.stage();

    round.elapsed += time.delta();

    if round.stage() != stage {
      commands.spawn(Sound::Fanfare);
    }

    if clock.second.tick(time.delta()).just_finished() {
      round.score = round.score.saturating_add(
        u32::try_from(flock.iter().count()).unwrap_or(u32::MAX),
      );
    }
  }
}

#[cfg(test)]
mod tests {
  use {super::*, bevy::ecs::system::RunSystemOnce};

  #[test]
  fn judge() {
    #[track_caller]
    fn case(flock: usize, elapsed: u64, settled: bool, expected: &str) {
      let mut world = World::new();

      world.insert_resource(Round {
        elapsed: Duration::from_secs(elapsed),
        ..default()
      });

      world.init_resource::<NextState<Phase>>();
      world.init_resource::<Outcome>();

      if settled {
        world.resource_mut::<NextState<Phase>>().set(Phase::Title);
      }

      for _ in 0..flock {
        world.spawn(Starling);
      }

      world.run_system_once(Round::judge).unwrap();

      assert_eq!(
        (
          world.resource::<Outcome>().0.as_str(),
          matches!(
            world.resource::<NextState<Phase>>(),
            NextState::Pending(Phase::Over),
          ),
        ),
        (expected, !expected.is_empty()),
      );
    }

    case(1, 149, false, "");
    case(0, 149, false, "GAME OVER");
    case(1, 150, false, "ROOST");
    case(0, 150, false, "GAME OVER");
    case(0, 150, true, "");
  }

  #[test]
  fn tick() {
    #[track_caller]
    fn case(spent: u64, elapsed: u64, expected: (u64, u32), cues: &[Sound]) {
      let mut world = World::new();

      let mut time = Time::<()>::default();
      time.advance_by(Duration::from_millis(elapsed));

      world.insert_resource(time);
      world.init_resource::<Clock>();

      world.insert_resource(Round {
        elapsed: Duration::from_secs(spent),
        ..default()
      });

      world.spawn(Starling);
      world.spawn(Starling);

      world.run_system_once(Round::tick).unwrap();

      assert_eq!(
        world
          .query::<&Sound>()
          .iter(&world)
          .copied()
          .collect::<Vec<Sound>>(),
        cues,
      );

      let round = world.resource::<Round>();

      assert_eq!((round.remaining(), round.score), expected);
    }

    case(0, 500, (150, 0), &[]);
    case(0, 1000, (149, 2), &[]);
    case(49, 1000, (100, 2), &[Sound::Fanfare]);
  }
}
