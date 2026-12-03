use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Resource)]
pub(crate) struct Round {
  pub(crate) number: u8,
  pub(crate) score: u32,
  pub(crate) shape: Shape,
  pub(crate) snips: u32,
  pub(crate) strikes: u8,
  pub(crate) verdict: Option<u8>,
}

impl Round {
  const BONUS: u32 = 5;

  const JOLT: f32 = 3.0;

  pub(crate) const PASS: u8 = 60;

  const STRIKES: u8 = 2;

  pub(crate) fn advance(
    time: Res<Time>,
    mut clock: ResMut<Clock>,
    mut hedge: ResMut<Hedge>,
    mut rng: ResMut<Rng>,
    mut round: ResMut<Round>,
  ) {
    if round.verdict.is_none()
      || !clock.verdict.tick(time.delta()).just_finished()
    {
      return;
    }

    let number = round.number.saturating_add(1);

    *round = Round {
      number,
      shape: Shape::commission(number, &mut rng),
      verdict: None,
      ..*round
    };

    *clock = Clock::new(*round);
    *hedge = Hedge::new(round.shape);
  }

  pub(crate) fn caption(self) -> String {
    let Some(score) = self.verdict else {
      return format!("COMMISSION {}: {}", self.number, self.shape.name());
    };

    let word = match score {
      90.. => "EXQUISITE",
      75.. => "CHARMING",
      Self::PASS.. => "PASSABLE",
      _ => "DREADFUL",
    };

    format!("{word}! MATCH {score}")
  }

  pub(crate) fn duration(self) -> f32 {
    15.0 + 3.0 * f32::from(self.stage().min(3))
  }

  pub(crate) fn judge(
    hedge: Res<Hedge>,
    time: Res<Time>,
    mut clock: ResMut<Clock>,
    mut next: ResMut<NextState<Phase>>,
    mut outcome: ResMut<Outcome>,
    mut round: ResMut<Round>,
    mut shake: ResMut<Shake>,
  ) {
    if !clock.snail.tick(time.delta()).just_finished() {
      return;
    }

    let score = hedge.score();

    if score < Self::PASS {
      round.strikes += 1;
      shake.jolt(Self::JOLT);
    } else {
      round.score += u32::from(score)
        + Self::BONUS * u32::try_from(hedge.blossoms.len()).unwrap_or_default();
    }

    round.verdict = Some(score);

    if round.strikes >= Self::STRIKES {
      outcome.0 = "SACKED".into();
      next.set(Phase::Over);
    }
  }

  pub(crate) fn oracle(self, rng: &mut Rng) -> Option<&mut Rng> {
    (self.number > 1).then_some(rng)
  }

  pub(crate) fn period(self) -> f32 {
    (0.6 - 0.04 * f32::from(self.stage())).max(0.16)
  }

  pub(crate) fn sprouts(self) -> usize {
    usize::from(self.stage() / 3) + 2
  }

  fn stage(self) -> u8 {
    self.number.saturating_sub(1)
  }

  pub(crate) fn trimming(round: Res<Round>) -> bool {
    round.verdict.is_none()
  }
}

impl Default for Round {
  fn default() -> Self {
    Self {
      number: 1,
      score: 0,
      shape: Shape::Square,
      snips: 0,
      strikes: 0,
      verdict: None,
    }
  }
}

#[cfg(test)]
mod tests {
  use {super::*, bevy::ecs::system::RunSystemOnce, std::time::Duration};

  fn world(round: Round, elapsed: u64) -> World {
    let mut world = World::new();

    let mut time = Time::<()>::default();
    time.advance_by(Duration::from_millis(elapsed));

    world.insert_resource(Rng::new(1));
    world.insert_resource(round);
    world.insert_resource(time);
    world.init_resource::<Clock>();
    world.init_resource::<Hedge>();
    world.init_resource::<NextState<Phase>>();
    world.init_resource::<Outcome>();
    world.init_resource::<Shake>();

    world
  }

  #[test]
  fn advance() {
    #[track_caller]
    fn case(verdict: Option<u8>, elapsed: u64, expected: (Round, f32, usize)) {
      let mut world = world(
        Round {
          score: 70,
          snips: 8,
          strikes: 1,
          verdict,
          ..default()
        },
        elapsed,
      );

      world.run_system_once(Round::advance).unwrap();

      assert_eq!(
        (
          *world.resource::<Round>(),
          world.resource::<Clock>().snail.duration().as_secs_f32(),
          world.resource::<Hedge>().target.len(),
        ),
        expected,
      );
    }

    let round = Round {
      score: 70,
      snips: 8,
      strikes: 1,
      ..default()
    };

    case(None, 2000, (round, 15.0, 120));

    case(
      Some(70),
      1900,
      (
        Round {
          verdict: Some(70),
          ..round
        },
        15.0,
        120,
      ),
    );

    case(
      Some(70),
      2000,
      (
        Round {
          number: 2,
          shape: Shape::Mushroom,
          ..round
        },
        18.0,
        144,
      ),
    );
  }

  #[test]
  fn caption() {
    #[track_caller]
    fn case(verdict: Option<u8>, expected: &str) {
      assert_eq!(
        Round {
          verdict,
          ..default()
        }
        .caption(),
        expected,
      );
    }

    case(None, "COMMISSION 1: SQUARE");
    case(Some(59), "DREADFUL! MATCH 59");
    case(Some(60), "PASSABLE! MATCH 60");
    case(Some(75), "CHARMING! MATCH 75");
    case(Some(90), "EXQUISITE! MATCH 90");
  }

  #[test]
  fn judge() {
    #[track_caller]
    fn case(
      trimmed: bool,
      strikes: u8,
      elapsed: u64,
      expected: (u32, u8, Option<u8>, &str, bool),
    ) {
      let mut world = world(
        Round {
          strikes,
          ..default()
        },
        elapsed,
      );

      let mut hedge = world.resource_mut::<Hedge>();

      hedge.blossoms.insert(I16Vec2::new(14, 7));

      if trimmed {
        hedge.leaves.retain(|cell| (14..26).contains(&cell.x));
      }

      world.run_system_once(Round::judge).unwrap();

      let round = world.resource::<Round>();

      assert_eq!(
        (
          round.score,
          round.strikes,
          round.verdict,
          world.resource::<Outcome>().0.as_str(),
          matches!(
            world.resource::<NextState<Phase>>(),
            NextState::Pending(Phase::Over),
          ),
        ),
        expected,
      );
    }

    case(false, 0, 14_900, (0, 0, None, "", false));
    case(false, 0, 15_000, (0, 1, Some(13), "", false));
    case(false, 1, 15_000, (0, 2, Some(13), "SACKED", true));
    case(true, 1, 15_000, (65, 1, Some(60), "", false));
  }

  #[test]
  fn oracle() {
    #[track_caller]
    fn case(number: u8, expected: bool) {
      assert_eq!(
        Round {
          number,
          ..default()
        }
        .oracle(&mut Rng::new(1))
        .is_some(),
        expected,
      );
    }

    case(1, false);
    case(2, true);
  }

  #[test]
  fn pace() {
    #[track_caller]
    fn case(number: u8, expected: (f32, f32, usize)) {
      let round = Round {
        number,
        ..default()
      };

      assert_eq!(
        (round.duration(), round.period(), round.sprouts()),
        expected
      );
    }

    case(0, (15.0, 0.6, 2));
    case(1, (15.0, 0.6, 2));
    case(2, (18.0, 0.56, 2));
    case(4, (24.0, 0.480_000_02, 3));
    case(255, (24.0, 0.16, 86));
  }

  #[test]
  fn trimming() {
    #[track_caller]
    fn case(verdict: Option<u8>, expected: bool) {
      let mut world = world(
        Round {
          verdict,
          ..default()
        },
        0,
      );

      assert_eq!(world.run_system_once(Round::trimming).unwrap(), expected);
    }

    case(None, true);
    case(Some(70), false);
  }
}
