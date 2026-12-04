use super::*;

#[derive(Clone, Copy, Debug, Default, PartialEq, Resource)]
pub(crate) struct Tally {
  pub(crate) delivered: u32,
  pub(crate) rescued: u32,
  pub(crate) score: u32,
  pub(crate) stormed: u8,
}

impl Tally {
  const STRIKES: u8 = 3;

  pub(crate) fn judge(
    tally: Res<Tally>,
    mut next: ResMut<NextState<Phase>>,
    mut outcome: ResMut<Outcome>,
  ) {
    if tally.stormed >= Self::STRIKES {
      outcome.0 = "CHECKED OUT".into();
      next.set(Phase::Over);
    }
  }
}

#[cfg(test)]
mod tests {
  use {super::*, bevy::ecs::system::RunSystemOnce};

  #[test]
  fn judge() {
    #[track_caller]
    fn case(stormed: u8, expected: (&str, bool)) {
      let mut world = World::new();

      world.insert_resource(Tally {
        stormed,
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
    case(3, ("CHECKED OUT", true));
  }
}
