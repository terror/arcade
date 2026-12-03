use super::*;

#[derive(Clone, Copy, Debug, Default, PartialEq, Resource)]
pub(crate) struct Round {
  pub(crate) cup: Option<u8>,
  pub(crate) drops: u32,
  pub(crate) flips: u32,
  pub(crate) score: u32,
  pub(crate) streak: u32,
  pub(crate) strikes: u8,
}

impl Round {
  const BONUS: u32 = 9;

  const GROWTH: u8 = 3;

  const HASTE: f32 = 0.4;

  const MERCY: u32 = 3;

  const PATIENCE: f32 = 6.0;

  const POINTS: u32 = 10;

  const RUSH: f32 = 2.2;

  const STEP: u32 = 5;

  const STRIKES: u8 = 3;

  pub(crate) fn feed(&mut self, cup: u8, fed: bool) {
    self.cup = Some(cup);

    if !fed {
      self.streak = 0;
      self.strikes += 1;
      return;
    }

    self.streak += 1;
    self.score += Self::POINTS * self.streak.min(Self::BONUS);

    if self.streak.is_multiple_of(Self::MERCY) {
      self.strikes = self.strikes.saturating_sub(1);
    }
  }

  pub(crate) fn judge(
    round: Res<Round>,
    mut next: ResMut<NextState<Phase>>,
    mut outcome: ResMut<Outcome>,
  ) {
    if round.strikes >= Self::STRIKES {
      outcome.0 = "GAME OVER".into();
      next.set(Phase::Over);
    }
  }

  pub(crate) fn level(self) -> u8 {
    u8::try_from(self.drops / Self::STEP)
      .unwrap_or(u8::MAX)
      .saturating_add(1)
  }

  pub(crate) fn limit(self) -> Duration {
    Duration::from_secs_f32(
      (Self::PATIENCE - Self::HASTE * f32::from(self.level() - 1))
        .max(Self::RUSH),
    )
  }

  pub(crate) fn rows(self) -> i16 {
    if self.level() < Self::GROWTH {
      Lattice::ROWS - 2
    } else {
      Lattice::ROWS
    }
  }

  pub(crate) fn sleepers(self) -> usize {
    usize::from(self.level().saturating_sub(Self::GROWTH)) * 2
  }
}

#[cfg(test)]
mod tests {
  use {super::*, bevy::ecs::system::RunSystemOnce};

  #[test]
  fn feed() {
    #[track_caller]
    fn case(streak: u32, fed: bool, expected: (u32, u32, u8)) {
      let mut round = Round {
        streak,
        strikes: 2,
        ..default()
      };

      round.feed(4, fed);

      assert_eq!(
        round,
        Round {
          cup: Some(4),
          score: expected.0,
          streak: expected.1,
          strikes: expected.2,
          ..default()
        },
      );
    }

    case(0, true, (10, 1, 2));
    case(2, true, (30, 3, 1));
    case(20, true, (90, 21, 1));
    case(2, false, (0, 0, 3));
  }

  #[test]
  fn judge() {
    #[track_caller]
    fn case(strikes: u8, expected: (&str, bool)) {
      let mut world = World::new();

      world.insert_resource(Round {
        strikes,
        ..default()
      });

      world.init_resource::<NextState<Phase>>();
      world.init_resource::<Outcome>();

      world.run_system_once(Round::judge).unwrap();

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
    case(3, ("GAME OVER", true));
  }

  #[test]
  fn pace() {
    #[track_caller]
    fn case(drops: u32, expected: (u8, f32, i16, usize)) {
      let round = Round { drops, ..default() };

      assert_eq!(
        (
          round.level(),
          round.limit().as_secs_f32(),
          round.rows(),
          round.sleepers(),
        ),
        expected,
      );
    }

    case(0, (1, 6.0, 3, 0));
    case(4, (1, 6.0, 3, 0));
    case(5, (2, 5.6, 3, 0));
    case(10, (3, 5.2, 5, 0));
    case(20, (5, 4.4, 5, 4));
    case(9999, (255, 2.2, 5, 504));
  }
}
