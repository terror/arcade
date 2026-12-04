use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Resource)]
pub(crate) struct Progress {
  pub(crate) level: u8,
  pub(crate) lives: u8,
  pub(crate) returns: u32,
  pub(crate) score: u32,
}

impl Progress {
  const LIVES: u8 = 3;

  pub(crate) fn judge(
    progress: Res<Progress>,
    mut next: ResMut<NextState<Phase>>,
    mut outcome: ResMut<Outcome>,
  ) {
    if progress.lives == 0 {
      outcome.0 = "GAME OVER".into();
      next.set(Phase::Over);
    }
  }
}

impl Default for Progress {
  fn default() -> Self {
    Self {
      level: 1,
      lives: Self::LIVES,
      returns: 0,
      score: 0,
    }
  }
}

#[cfg(test)]
mod tests {
  use {super::*, bevy::ecs::system::RunSystemOnce};

  #[test]
  fn judge() {
    #[track_caller]
    fn case(lives: u8, expected: (&str, bool)) {
      let mut world = World::new();

      world.insert_resource(Progress { lives, ..default() });

      world.init_resource::<NextState<Phase>>();
      world.init_resource::<Outcome>();

      world.run_system_once(Progress::judge).unwrap();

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
}
