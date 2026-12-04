use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Resource)]
pub(crate) struct Round {
  pub(crate) aimed: u32,
  pub(crate) chain: Option<u16>,
  pub(crate) number: u16,
  pub(crate) quota: u16,
  pub(crate) score: u32,
  pub(crate) turns: u32,
}

impl Round {
  const BRISK: f32 = 4.0;

  const FUSE: f32 = 6.0;

  const HASTE: f32 = 0.2;

  const POPUP: f32 = 0.9;

  const QUOTA: u16 = 2;

  const TALLY: f32 = -86.0;

  pub(crate) fn advance(&mut self) {
    self.aimed += u32::from(self.turns > 0);
    self.number += 1;
    self.quota += 1;
    self.turns = 0;
  }

  pub(crate) fn fuse(self) -> f32 {
    (Self::FUSE - Self::HASTE * f32::from(self.number.saturating_sub(1)))
      .max(Self::BRISK)
  }

  pub(crate) fn judge(
    chain: Res<Chain>,
    mut commands: Commands,
    mut next: ResMut<NextState<Phase>>,
    mut outcome: ResMut<Outcome>,
    mut round: ResMut<Round>,
  ) {
    if !chain.spent() {
      return;
    }

    let length = u16::try_from(chain.launches.len()).unwrap_or(u16::MAX);

    let points = u32::from(length).pow(2);

    round.chain = Some(length);
    round.score += points;

    commands.spawn((
      Label::new(format!("+{points}"), Ink::Gold, 2),
      Lifetime::new(Self::POPUP),
      Transform::from_xyz(0.0, Self::TALLY, 6.0),
      Transient,
    ));

    if round.passed() {
      commands.spawn(Sound::Fanfare);
    } else {
      outcome.0 = "FIZZLE".into();
      next.set(Phase::Over);
    }
  }

  pub(crate) fn passed(self) -> bool {
    self.chain.is_some_and(|chain| chain >= self.quota)
  }
}

impl Default for Round {
  fn default() -> Self {
    Self {
      aimed: 0,
      chain: None,
      number: 1,
      quota: Self::QUOTA,
      score: 0,
      turns: 0,
    }
  }
}

#[cfg(test)]
mod tests {
  use {super::*, bevy::ecs::system::RunSystemOnce, std::time::Duration};

  #[test]
  fn fuse() {
    #[track_caller]
    fn case(number: u16, expected: f32) {
      assert_eq!(
        Round {
          number,
          ..default()
        }
        .fuse(),
        expected,
      );
    }

    case(0, 6.0);
    case(1, 6.0);
    case(3, 5.6);
    case(40, 4.0);
  }

  #[test]
  fn judge() {
    #[track_caller]
    fn case(
      fired: usize,
      quota: u16,
      expected: (Option<u16>, u32, &str, bool, usize, &[Sound]),
    ) {
      let mut world = World::new();

      let mut timer = Timer::default();
      timer.tick(Duration::ZERO);

      world.insert_resource(Chain {
        fired,
        launches: Rack::opening().reaction(),
        timer,
      });

      world.insert_resource(Round {
        quota,
        score: 1,
        ..default()
      });

      world.init_resource::<NextState<Phase>>();
      world.init_resource::<Outcome>();

      world.run_system_once(Round::judge).unwrap();

      let popups = world.query::<&Transient>().iter(&world).count();

      let sounds = world
        .query::<&Sound>()
        .iter(&world)
        .copied()
        .collect::<Vec<Sound>>();

      let round = *world.resource::<Round>();

      assert_eq!(
        (
          round.chain,
          round.score,
          world.resource::<Outcome>().0.as_str(),
          matches!(
            world.resource::<NextState<Phase>>(),
            NextState::Pending(Phase::Over),
          ),
          popups,
          sounds.as_slice(),
        ),
        expected,
      );
    }

    case(2, 3, (None, 1, "", false, 0, &[]));
    case(3, 3, (Some(3), 10, "", false, 1, &[Sound::Fanfare]));
    case(3, 4, (Some(3), 10, "FIZZLE", true, 1, &[]));
  }
}
