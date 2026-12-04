use super::*;

pub(crate) struct Bellhop;

impl Bellhop {
  fn reset(
    transients: Query<Entity, With<Transient>>,
    mut commands: Commands,
    mut desk: ResMut<Desk>,
    mut lift: ResMut<Lift>,
    mut tally: ResMut<Tally>,
  ) {
    *desk = Desk::default();
    *lift = Lift::default();
    *tally = Tally::default();

    for transient in &transients {
      commands.entity(transient).despawn();
    }
  }
}

impl Plugin for Bellhop {
  fn build(&self, app: &mut App) {
    app
      .init_resource::<Desk>()
      .init_resource::<Lift>()
      .init_resource::<Tally>()
      .add_systems(Startup, Hotel::setup)
      .add_systems(OnEnter(Phase::Playing), Self::reset)
      .add_systems(
        FixedUpdate,
        (
          Desk::arrive,
          Lift::travel,
          Lift::serve,
          Guest::fret,
          Guest::walk,
          Tally::judge,
        )
          .chain()
          .run_if(in_state(Phase::Playing)),
      )
      .add_systems(
        Update,
        (
          Lift::steer.run_if(in_state(Phase::Playing)),
          Guest::point,
          Hud::sync,
          Lift::draw,
          Meter::sync,
        ),
      );
  }
}

#[cfg(test)]
mod tests {
  use {
    super::*,
    bevy::{
      ecs::system::RunSystemOnce, state::app::StatesPlugin,
      time::TimeUpdateStrategy,
    },
    std::time::Duration,
  };

  fn world(seed: u32) -> World {
    let mut world = World::new();

    world.insert_resource(Rng::new(seed));
    world.init_resource::<Controls>();
    world.init_resource::<Desk>();
    world.init_resource::<Lift>();
    world.init_resource::<NextState<Phase>>();
    world.init_resource::<Outcome>();
    world.init_resource::<Shake>();
    world.init_resource::<Skin>();
    world.init_resource::<Status>();
    world.init_resource::<Tally>();
    world.init_resource::<Time>();
    world.init_resource::<Time<Virtual>>();

    world
  }

  fn run(world: &mut World, millis: u64, limit: u32) -> u32 {
    let mut schedule = Schedule::default();

    schedule.add_systems(
      (
        Desk::arrive,
        Lift::travel,
        Lift::serve,
        Guest::fret,
        Guest::walk,
        Tally::judge,
        Hud::sync,
      )
        .chain(),
    );

    let mut ticks = 0;

    while ticks < limit
      && matches!(world.resource::<NextState<Phase>>(), NextState::Unchanged)
    {
      world
        .resource_mut::<Time>()
        .advance_by(Duration::from_millis(millis));

      schedule.run(world);

      ticks += 1;
    }

    ticks
  }

  fn press(world: &mut World, controls: fn() -> Controls, count: u8) {
    for _ in 0..count {
      world.insert_resource(controls());
      world.run_system_once(Lift::steer).unwrap();
    }

    world.insert_resource(Controls::default());
  }

  fn status<const N: usize>(
    world: &World,
    keys: [&str; N],
  ) -> [Option<String>; N] {
    keys.map(|key| world.resource::<Status>().get(key).map(String::from))
  }

  #[test]
  fn express() {
    let mut world = world(1);

    let tap = || Controls {
      tap: true,
      ..default()
    };

    press(&mut world, tap, 1);
    run(&mut world, 10, 120);

    let top = status(&world, ["floor"]);

    press(&mut world, tap, 1);
    run(&mut world, 10, 120);

    assert_eq!(
      [top, status(&world, ["floor"])],
      [[Some("6".into())], [Some("1".into())]],
    );
  }

  #[test]
  fn idle() {
    for seed in 1..=8 {
      let mut world = world(seed);

      let ticks = run(&mut world, 100, 600);

      assert_eq!(
        (
          ticks,
          status(&world, ["delivered", "floor", "stormed"]),
          world.resource::<Outcome>().0.as_str(),
          matches!(
            world.resource::<NextState<Phase>>(),
            NextState::Pending(Phase::Over),
          ),
        ),
        (
          351,
          [Some("0".into()), Some("1".into()), Some("3".into())],
          "CHECKED OUT",
          true,
        ),
      );
    }
  }

  #[test]
  fn opening() {
    let mut world = world(1);

    press(
      &mut world,
      || Controls {
        turn: Some(Direction::Up),
        ..default()
      },
      3,
    );

    run(&mut world, 10, 200);

    let fetched = status(&world, ["floor", "riding", "waiting"]);

    press(
      &mut world,
      || Controls {
        turn: Some(Direction::Down),
        ..default()
      },
      3,
    );

    run(&mut world, 10, 200);

    assert_eq!(
      (
        fetched,
        status(&world, ["delivered", "floor", "riding", "score"]),
      ),
      (
        [Some("4".into()), Some("1".into()), Some("0".into())],
        [
          Some("1".into()),
          Some("1".into()),
          Some("0".into()),
          Some("20".into()),
        ],
      ),
    );
  }

  #[test]
  fn plugin() {
    let mut app = App::new();

    app
      .add_plugins((MinimalPlugins, StatesPlugin))
      .init_state::<Phase>()
      .insert_resource(Rng::new(1))
      .insert_resource(TimeUpdateStrategy::ManualDuration(
        Duration::from_millis(100),
      ))
      .init_resource::<Assets<Image>>()
      .init_resource::<Controls>()
      .init_resource::<Outcome>()
      .init_resource::<Shake>()
      .init_resource::<Status>()
      .add_plugins(Bellhop);

    app.update();

    let title = status(app.world(), ["floor", "score", "waiting"]);

    app
      .world_mut()
      .resource_mut::<NextState<Phase>>()
      .set(Phase::Playing);

    for _ in 0..3 {
      app.update();
    }

    assert_eq!(
      [title, status(app.world(), ["floor", "score", "waiting"])],
      [
        [Some("1".into()), Some("0".into()), Some("0".into())],
        [Some("1".into()), Some("0".into()), Some("1".into())],
      ],
    );
  }

  #[test]
  fn reset() {
    let mut world = world(1);

    world.insert_resource(Desk {
      arrived: 9,
      wait: 2.0,
    });

    world.insert_resource(Lift {
      floor: 4,
      goal: 5,
      gummed: true,
      height: 99.0,
      ..default()
    });

    world.insert_resource(Tally {
      delivered: 2,
      rescued: 1,
      score: 30,
      stormed: 3,
    });

    world.spawn(Guest {
      goal: 1,
      kind: Kind::Imp,
      mood: 1.0,
      place: Place::Car(0),
      ticket: 0,
    });

    world.spawn(Transient);

    world.run_system_once(Bellhop::reset).unwrap();

    assert_eq!(
      (
        *world.resource::<Desk>(),
        *world.resource::<Lift>(),
        *world.resource::<Tally>(),
        world.query::<&Transient>().iter(&world).count(),
      ),
      (Desk::default(), Lift::default(), Tally::default(), 0),
    );
  }
}
