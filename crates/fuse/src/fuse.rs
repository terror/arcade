use super::*;

pub(crate) struct Fuse;

impl Fuse {
  fn reset(
    transients: Query<Entity, With<Transient>>,
    mut chain: ResMut<Chain>,
    mut commands: Commands,
    mut cursor: ResMut<Cursor>,
    mut rack: ResMut<Rack>,
    mut round: ResMut<Round>,
    mut wick: ResMut<Wick>,
  ) {
    *chain = Chain::default();
    *cursor = Cursor::default();
    *rack = Rack::default();
    *round = Round::default();
    *wick = Wick::default();

    for transient in &transients {
      commands.entity(transient).despawn();
    }
  }
}

impl Plugin for Fuse {
  fn build(&self, app: &mut App) {
    app
      .init_resource::<Chain>()
      .init_resource::<Cursor>()
      .init_resource::<Rack>()
      .init_resource::<Round>()
      .init_resource::<Wick>()
      .add_systems(Startup, Yard::setup)
      .add_systems(OnEnter(Phase::Playing), Self::reset)
      .add_systems(
        FixedUpdate,
        (
          Wick::burn,
          Chain::step,
          Round::judge,
          Chain::settle,
          Flare::fly,
          Spectator::bob,
        )
          .chain()
          .run_if(in_state(Phase::Playing)),
      )
      .add_systems(
        Update,
        (
          Cursor::steer.run_if(in_state(Phase::Playing)),
          Hud::sync.run_if(
            resource_changed::<Cursor>.or_eager(resource_changed::<Round>),
          ),
          Rack::draw.run_if(
            resource_changed::<Cursor>.or_eager(resource_changed::<Rack>),
          ),
          Wick::draw.run_if(resource_changed::<Wick>),
        ),
      );
  }
}

#[cfg(test)]
mod tests {
  use {
    super::*,
    bevy::{ecs::system::RunSystemOnce, state::app::StatesPlugin},
    std::time::Duration,
  };

  fn fizzled(world: &World) -> bool {
    matches!(
      world.resource::<NextState<Phase>>(),
      NextState::Pending(Phase::Over),
    )
  }

  fn tick(world: &mut World) {
    world.run_system_once(Wick::burn).unwrap();
    world.run_system_once(Chain::step).unwrap();
    world.run_system_once(Round::judge).unwrap();
    world.run_system_once(Chain::settle).unwrap();
  }

  fn world() -> World {
    let mut world = World::new();

    let mut time = Time::<()>::default();
    time.advance_by(Duration::from_millis(100));

    world.insert_resource(Rng::new(1));
    world.insert_resource(time);
    world.init_resource::<Chain>();
    world.init_resource::<Cursor>();
    world.init_resource::<NextState<Phase>>();
    world.init_resource::<Outcome>();
    world.init_resource::<Rack>();
    world.init_resource::<Round>();
    world.init_resource::<Skin>();
    world.init_resource::<Time<Virtual>>();
    world.init_resource::<Wick>();

    world
  }

  #[test]
  fn idle_game_fizzles() {
    let mut world = world();

    let ticks = (0..5000)
      .take_while(|_| {
        tick(&mut world);
        !fizzled(&world)
      })
      .count();

    assert_eq!(
      (
        ticks,
        *world.resource::<Round>(),
        world.resource::<Outcome>().0.as_str(),
      ),
      (
        400,
        Round {
          aimed: 0,
          chain: Some(2),
          number: 5,
          quota: 6,
          score: 218,
          turns: 0,
        },
        "FIZZLE",
      ),
    );
  }

  #[test]
  fn opening() {
    #[track_caller]
    fn case(inputs: Vec<Controls>, expected: (u32, u16, u32), ticks: usize) {
      let mut world = world();

      for controls in inputs {
        world.insert_resource(controls);
        world.run_system_once(Cursor::steer).unwrap();
      }

      let elapsed = (0..500)
        .take_while(|_| {
          tick(&mut world);
          world.resource::<Round>().number == 1 && !fizzled(&world)
        })
        .count();

      assert_eq!(
        (*world.resource::<Round>(), elapsed),
        (
          Round {
            aimed: expected.0,
            chain: Some(expected.1),
            number: 2,
            quota: 3,
            score: expected.2,
            turns: 0,
          },
          ticks,
        ),
      );
    }

    let tap = || Controls {
      tap: true,
      ..default()
    };

    let point = Controls {
      pointer: Some(Vec2::new(-12.0, 36.0)),
      ..default()
    };

    case(vec![], (0, 3, 9), 74);
    case(vec![tap()], (1, 6, 36), 85);
    case(vec![point, tap()], (1, 9, 81), 94);
  }

  #[test]
  fn plugin() {
    let mut app = App::new();

    app
      .add_plugins((MinimalPlugins, StatesPlugin))
      .insert_state(Phase::Playing)
      .insert_resource(Rng::new(1))
      .init_resource::<Assets<Image>>()
      .init_resource::<Controls>()
      .init_resource::<Outcome>()
      .init_resource::<Shake>()
      .init_resource::<Status>()
      .add_plugins(Fuse);

    app.update();
    app.world_mut().run_schedule(FixedUpdate);

    let world = app.world_mut();

    let pixels = world
      .query::<&Canvas>()
      .single(world)
      .unwrap()
      .0
      .pixels()
      .count();

    let status = world.resource::<Status>();

    assert_eq!(
      (
        ["chain", "cursor", "quota", "round", "score"]
          .map(|key| status.get(key)),
        pixels,
      ),
      (
        [Some(""), Some("3,3"), Some("2"), Some("1"), Some("0")],
        4304
      ),
    );
  }

  #[test]
  fn reset() {
    let mut world = World::new();

    world.insert_resource(Chain {
      fired: 1,
      ..default()
    });

    world.insert_resource(Cursor(I16Vec2::ZERO));
    world.insert_resource(Rack::parse(&["N"]));

    world.insert_resource(Round {
      aimed: 2,
      chain: Some(1),
      number: 4,
      quota: 5,
      score: 60,
      turns: 3,
    });

    world.insert_resource(Wick::new(1.0));

    world.spawn(Flare { dud: false });
    world.spawn(Transient);

    world.run_system_once(Fuse::reset).unwrap();

    let transients = world.query::<&Transient>().iter(&world).count();

    assert_eq!(
      (
        world.resource::<Chain>(),
        world.resource::<Cursor>(),
        world.resource::<Rack>(),
        world.resource::<Round>(),
        world.resource::<Wick>(),
        transients,
      ),
      (
        &Chain::default(),
        &Cursor::default(),
        &Rack::default(),
        &Round::default(),
        &Wick::default(),
        0,
      ),
    );
  }
}
