use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Resource)]
pub(crate) struct Round {
  pub(crate) combo: u32,
  pub(crate) cracked: u32,
  pub(crate) guard: f32,
  pub(crate) hearts: u8,
  pub(crate) score: u32,
  pub(crate) squashed: u32,
}

impl Round {
  const CORD: f32 = 24.0;

  pub(crate) const GUARD: f32 = 1.2;

  const HEARTS: u8 = 3;

  const SLACK: f32 = 3.0;

  const STAGES: u8 = 8;

  const STEP: u32 = 10;

  const STREAK: u32 = 9;

  pub(crate) fn judge(
    round: Res<Round>,
    mut next: ResMut<NextState<Phase>>,
    mut outcome: ResMut<Outcome>,
  ) {
    if round.hearts == 0 {
      outcome.0 = "GAME OVER".into();
      next.set(Phase::Over);
    }
  }

  pub(crate) fn length(self) -> f32 {
    Self::CORD + Self::SLACK * f32::from(self.stage())
  }

  pub(crate) fn squash(&mut self, kind: Kind) -> bool {
    let stage = self.stage();

    self.combo += 1;
    self.cracked += u32::from(kind == Kind::Husk);
    self.score += kind.points() * self.combo.min(Self::STREAK);
    self.squashed += 1;

    self.stage() > stage
  }

  pub(crate) fn stage(self) -> u8 {
    u8::try_from(self.squashed / Self::STEP)
      .unwrap_or(Self::STAGES)
      .min(Self::STAGES)
  }
}

impl Default for Round {
  fn default() -> Self {
    Self {
      combo: 0,
      cracked: 0,
      guard: 0.0,
      hearts: Self::HEARTS,
      score: 0,
      squashed: 0,
    }
  }
}

#[cfg(test)]
mod tests {
  use {super::*, bevy::ecs::system::RunSystemOnce};

  #[test]
  fn judge() {
    #[track_caller]
    fn case(hearts: u8, expected: (&str, bool)) {
      let mut world = World::new();

      world.insert_resource(Round {
        hearts,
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

    case(1, ("", false));
    case(0, ("GAME OVER", true));
  }

  #[test]
  fn squash() {
    #[track_caller]
    fn case(
      kind: Kind,
      combo: u32,
      squashed: u32,
      expected: (bool, u32, u32, u32, u32),
    ) {
      let mut round = Round {
        combo,
        squashed,
        ..default()
      };

      let grew = round.squash(kind);

      assert_eq!(
        (
          grew,
          round.combo,
          round.cracked,
          round.score,
          round.squashed,
        ),
        expected,
      );
    }

    case(Kind::Wasp, 0, 0, (false, 1, 0, 10, 1));
    case(Kind::Husk, 1, 9, (true, 2, 1, 60, 10));
    case(Kind::Wasp, 20, 89, (false, 21, 0, 90, 90));
  }

  #[test]
  fn stage_and_length() {
    #[track_caller]
    fn case(squashed: u32, expected: (u8, f32)) {
      let round = Round {
        squashed,
        ..default()
      };

      assert_eq!((round.stage(), round.length()), expected);
    }

    case(0, (0, 24.0));
    case(9, (0, 24.0));
    case(10, (1, 27.0));
    case(80, (8, 48.0));
    case(9999, (8, 48.0));
  }
}
