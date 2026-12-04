use super::*;

pub(crate) struct Toggle;

impl Toggle {
  fn reset(
    transients: Query<Entity, With<Transient>>,
    mut clock: ResMut<Clock>,
    mut commands: Commands,
    mut hopper: ResMut<Hopper>,
    mut lattice: ResMut<Lattice>,
    mut round: ResMut<Round>,
  ) {
    *clock = Clock::default();
    *hopper = Hopper::default();
    *lattice = Lattice::default();
    *round = Round::default();

    for transient in &transients {
      commands.entity(transient).despawn();
    }
  }
}

impl Plugin for Toggle {
  fn build(&self, app: &mut App) {
    app
      .init_resource::<Clock>()
      .init_resource::<Hopper>()
      .init_resource::<Lattice>()
      .init_resource::<Round>()
      .add_systems(Startup, Board::setup)
      .add_systems(OnEnter(Phase::Playing), Self::reset)
      .add_systems(
        FixedUpdate,
        (
          Hopper::tick,
          Hopper::refill,
          Ball::roll,
          Ball::land,
          Lattice::escalate,
        )
          .chain()
          .after(Motion)
          .run_if(in_state(Phase::Playing)),
      )
      .add_systems(
        Update,
        (
          Aim::follow.run_if(
            resource_changed::<Hopper>.or_eager(resource_changed::<Lattice>),
          ),
          Gauge::draw.run_if(resource_changed::<Clock>),
          Hopper::draw.run_if(resource_changed::<Hopper>),
          Hopper::steer.run_if(in_state(Phase::Playing)),
          Hud::sync.run_if(
            resource_changed::<Hopper>.or_eager(resource_changed::<Round>),
          ),
          Lattice::draw.run_if(resource_changed::<Lattice>),
          Round::judge.run_if(resource_changed::<Round>),
        ),
      );
  }
}

#[cfg(test)]
mod tests {
  use {super::*, bevy::ecs::system::RunSystemOnce};

  #[test]
  fn opening() {
    let mut world = World::new();

    world.insert_resource(Rng::new(1));
    world.init_resource::<Clock>();
    world.init_resource::<Hopper>();
    world.init_resource::<Lattice>();
    world.init_resource::<NextState<Phase>>();
    world.init_resource::<Outcome>();
    world.init_resource::<Round>();
    world.init_resource::<Shake>();
    world.init_resource::<Skin>();
    world.init_resource::<Time>();

    let expected = [
      (Some(2), 3, 10, 1, 0),
      (Some(3), 6, 10, 0, 1),
      (Some(1), 9, 10, 0, 2),
      (Some(3), 12, 10, 0, 3),
    ];

    for (drops, (cup, flips, score, streak, strikes)) in (1..).zip(expected) {
      assert_eq!(
        Some(
          world
            .resource::<Lattice>()
            .route(world.resource::<Hopper>().chute)
            .0
        ),
        cup,
      );

      world.resource_mut::<Hopper>().armed = true;

      world.run_system_once(Hopper::tick).unwrap();
      world.run_system_once(Hopper::refill).unwrap();

      while let Ok((glide, mut transform)) = world
        .query::<(&Glide, &mut Transform)>()
        .single_mut(&mut world)
      {
        transform.translation = glide.target.extend(0.0);

        world.run_system_once(Ball::roll).unwrap();
        world.run_system_once(Ball::land).unwrap();
      }

      assert_eq!(
        *world.resource::<Round>(),
        Round {
          cup,
          drops,
          flips,
          score,
          streak,
          strikes,
        },
      );
    }

    world.run_system_once(Round::judge).unwrap();

    assert_eq!(
      (
        world.resource::<Outcome>().0.as_str(),
        matches!(
          world.resource::<NextState<Phase>>(),
          NextState::Pending(Phase::Over),
        ),
        world.resource::<Hopper>().dealt,
      ),
      ("GAME OVER", true, 8),
    );
  }

  #[test]
  fn reset() {
    let mut world = World::new();

    let mut clock = Clock::default();
    clock.0.tick(Duration::from_secs(3));

    world.insert_resource(clock);

    world.insert_resource(Hopper {
      armed: true,
      chute: 0,
      dealt: 9,
      queue: [Ink::Gold].into(),
    });

    world.insert_resource(Lattice {
      paddles: HashMap::new(),
      rows: 5,
    });

    world.insert_resource(Round {
      drops: 9,
      strikes: 3,
      ..default()
    });

    world.spawn(Ball {
      cell: I16Vec2::ZERO,
      ink: Ink::Gold,
    });

    world.spawn(Transient);
    world.spawn(Funnel);

    world.run_system_once(Toggle::reset).unwrap();

    let counts = (
      world.query::<&Transient>().iter(&world).count(),
      world.query::<&Funnel>().iter(&world).count(),
    );

    assert_eq!(
      (
        world.resource::<Clock>().0.elapsed_secs(),
        world.resource::<Hopper>(),
        world.resource::<Lattice>(),
        *world.resource::<Round>(),
        counts,
      ),
      (
        0.0,
        &Hopper::default(),
        &Lattice::default(),
        Round::default(),
        (0, 1),
      ),
    );
  }
}
