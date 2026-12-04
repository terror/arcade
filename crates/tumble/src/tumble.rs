use super::*;

pub(crate) struct Tumble;

impl Tumble {
  fn reset(
    mut clock: ResMut<Clock>,
    mut hand: ResMut<Hand>,
    mut round: ResMut<Round>,
    mut well: ResMut<Well>,
  ) {
    *clock = Clock::default();
    *hand = Hand::default();
    *round = Round::default();
    *well = Well::default();
  }
}

impl Plugin for Tumble {
  fn build(&self, app: &mut App) {
    app
      .init_resource::<Clock>()
      .init_resource::<Hand>()
      .init_resource::<Round>()
      .init_resource::<Well>()
      .add_systems(Startup, Board::setup)
      .add_systems(OnEnter(Phase::Playing), Self::reset)
      .add_systems(
        FixedUpdate,
        (Hand::slide, Hand::fall, Well::resolve, Hand::judge)
          .chain()
          .run_if(in_state(Phase::Playing)),
      )
      .add_systems(
        Update,
        (
          Hand::steer.run_if(in_state(Phase::Playing)),
          Hud::sync.run_if(resource_changed::<Round>),
          Well::draw.run_if(
            resource_changed::<Hand>.or_eager(resource_changed::<Well>),
          ),
        ),
      );
  }
}

#[cfg(test)]
mod tests {
  use {super::*, bevy::ecs::system::RunSystemOnce};

  #[test]
  fn reset() {
    let mut world = World::new();

    world.insert_resource(Clock {
      fall: Clock::once(9.0),
      settle: Clock::once(9.0),
      shift: Clock::once(9.0),
    });

    world.insert_resource(Hand {
      next: Piece::mono(Ink::Gold),
      piece: None,
      shifts: 1,
      turns: 2,
    });

    world.insert_resource(Round {
      chain: 1,
      cleared: 2,
      score: 30,
    });

    world.insert_resource(Well([(I16Vec2::ZERO, Ink::Aqua)].into()));

    world.run_system_once(Tumble::reset).unwrap();

    assert_eq!(
      (
        world.resource::<Clock>().fall.duration().as_secs_f32(),
        world.resource::<Hand>(),
        world.resource::<Round>(),
        world.resource::<Well>(),
      ),
      (0.6, &Hand::default(), &Round::default(), &Well::default()),
    );
  }
}
