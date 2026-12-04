use super::*;

pub(crate) struct Parcel;

impl Parcel {
  fn reset(
    transients: Query<Entity, With<Transient>>,
    mut belt: ResMut<Belt>,
    mut commands: Commands,
    mut ledger: ResMut<Ledger>,
    mut memo: ResMut<Memo>,
    mut pelican: ResMut<Pelican>,
    mut signs: ResMut<Signs>,
  ) {
    *belt = Belt::default();
    *ledger = Ledger::default();
    *memo = Memo::default();
    *pelican = Pelican::default();
    *signs = Signs::default();

    for transient in &transients {
      commands.entity(transient).despawn();
    }
  }
}

impl Plugin for Parcel {
  fn build(&self, app: &mut App) {
    app
      .init_resource::<Belt>()
      .init_resource::<Ledger>()
      .init_resource::<Memo>()
      .init_resource::<Pelican>()
      .init_resource::<Signs>()
      .add_systems(Startup, Depot::setup)
      .add_systems(OnEnter(Phase::Playing), Self::reset)
      .add_systems(
        FixedUpdate,
        (Belt::feed, Belt::convey, Memo::flutter, Flight::land)
          .chain()
          .run_if(in_state(Phase::Playing)),
      )
      .add_systems(
        Update,
        (
          (
            Pelican::stamp,
            Pelican::fling,
            Ledger::fluster,
            Ledger::judge,
          )
            .chain()
            .run_if(in_state(Phase::Playing)),
          Hud::sync,
          Paper::drift,
          Pelican::alert,
          Sign::point,
          Sign::show,
          Ticker::show,
        )
          .chain(),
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

  const KEYS: [&str; 5] = ["errors", "queue", "score", "sorted", "want"];

  fn app() -> App {
    let mut app = App::new();

    app
      .add_plugins((MinimalPlugins, StatesPlugin))
      .insert_resource(Rng::new(1))
      .insert_resource(TimeUpdateStrategy::ManualDuration(
        Duration::from_millis(50),
      ))
      .init_resource::<Assets<Image>>()
      .init_resource::<Controls>()
      .init_resource::<Outcome>()
      .init_resource::<Shake>()
      .init_resource::<Status>()
      .init_state::<Phase>()
      .add_plugins(Parcel)
      .add_systems(FixedUpdate, glide);

    start(&mut app);

    app
  }

  fn fling(app: &mut App, turn: Direction) {
    for _ in 0..200 {
      if status(app)[4] != "none" {
        break;
      }

      app.update();
    }

    app.insert_resource(Controls {
      turn: Some(turn),
      ..default()
    });

    app.update();

    app.insert_resource(Controls::default());
  }

  fn glide(mut glides: Query<(&Glide, &mut Transform)>) {
    for (glide, mut transform) in &mut glides {
      transform.translation = glide.target.extend(transform.translation.z);
    }
  }

  fn start(app: &mut App) {
    app
      .world_mut()
      .resource_mut::<NextState<Phase>>()
      .set(Phase::Playing);

    app.update();
  }

  fn status(app: &App) -> [String; 5] {
    KEYS.map(|key| {
      app
        .world()
        .resource::<Status>()
        .get(key)
        .unwrap_or_default()
        .into()
    })
  }

  #[test]
  fn flinging_the_opening_parcel() {
    #[track_caller]
    fn case(turn: Direction, expected: [&str; 5]) {
      let mut app = app();

      fling(&mut app, turn);

      assert_eq!(status(&app), expected.map(String::from));
    }

    case(Direction::Right, ["0", "0", "10", "1", "none"]);
    case(Direction::Left, ["1", "0", "0", "0", "none"]);
  }

  #[test]
  fn jamming_the_belt() {
    let mut app = app();

    fling(&mut app, Direction::Right);
    fling(&mut app, Direction::Up);

    for _ in 0..1000 {
      if *app.world().resource::<State<Phase>>().get() == Phase::Over {
        break;
      }

      app.update();
    }

    let over = (
      app
        .world()
        .resource::<Time<Virtual>>()
        .elapsed_secs()
        .floor(),
      app.world().resource::<Outcome>().0.clone(),
      status(&app),
    );

    start(&mut app);

    assert_eq!(
      (over, status(&app)),
      (
        (
          18.0,
          "SACKED".into(),
          ["1", "6", "10", "1", "up"].map(String::from),
        ),
        ["0", "0", "0", "0", "none"].map(String::from),
      ),
    );
  }

  #[test]
  fn reset() {
    let mut world = World::new();

    world.insert_resource(Belt {
      dealt: 9,
      primer: Some(Kind::Fragile),
      timer: Timer::from_seconds(9.0, TimerMode::Once),
    });

    world.insert_resource(Ledger {
      errors: 3,
      score: 30,
      sorted: 2,
      stamps: 1,
      streak: 1,
    });

    world.insert_resource(Memo {
      issued: 2,
      ..default()
    });

    world.insert_resource(Pelican { spent: true });

    world.insert_resource(Signs {
      down: Shape::Circle,
      left: Shape::Star,
      ..default()
    });

    world.spawn(Flight(Ink::Gold));

    world.spawn(Package {
      kind: Kind::Plain,
      shape: Shape::Circle,
      slot: 0,
      stamped: false,
    });

    let sign = world.spawn(Sign(Direction::Up)).id();

    world.run_system_once(Parcel::reset).unwrap();

    let transients = world.query::<&Transient>().iter(&world).count();

    assert_eq!(
      (
        world.resource::<Belt>(),
        world.resource::<Ledger>(),
        world.resource::<Memo>(),
        world.resource::<Pelican>(),
        world.resource::<Signs>(),
        transients,
        world.get_entity(sign).is_ok(),
      ),
      (
        &Belt::default(),
        &Ledger::default(),
        &Memo::default(),
        &Pelican::default(),
        &Signs::default(),
        0,
        true,
      ),
    );
  }
}
