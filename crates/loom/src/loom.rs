use super::*;

pub(crate) struct Loom;

impl Loom {
  fn reset(
    shuttles: Query<Entity, With<Shuttle>>,
    mut commands: Commands,
    mut knot: Single<&mut Knot>,
    mut scarf: ResMut<Scarf>,
    mut tally: ResMut<Tally>,
    mut warp: ResMut<Warp>,
  ) {
    **knot = Knot::default();
    *scarf = Scarf::default();
    *tally = Tally::default();
    *warp = Warp::default();

    for shuttle in &shuttles {
      commands.entity(shuttle).despawn();
    }
  }
}

impl Plugin for Loom {
  fn build(&self, app: &mut App) {
    app
      .init_resource::<Scarf>()
      .init_resource::<Tally>()
      .init_resource::<Warp>()
      .add_systems(Startup, Bench::setup)
      .add_systems(OnEnter(Phase::Playing), Self::reset)
      .add_systems(
        FixedUpdate,
        (
          Warp::tick,
          Warp::feed,
          Shuttle::slide,
          Shuttle::lapse,
          Shuttle::mark,
          Knot::pulse,
        )
          .chain()
          .run_if(in_state(Phase::Playing)),
      )
      .add_systems(
        Update,
        (
          (Shuttle::strike, Knot::claim).run_if(in_state(Phase::Playing)),
          (Spool::show, Tally::fray, Tally::judge)
            .run_if(resource_changed::<Tally>),
          Scarf::draw.run_if(resource_changed::<Scarf>),
          Ring::flash,
          Hud::sync,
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
      .add_plugins(Loom);

    start(&mut app);

    app
  }

  fn start(app: &mut App) {
    app
      .world_mut()
      .resource_mut::<NextState<Phase>>()
      .set(Phase::Playing);

    app.update();
  }

  fn status(app: &App, keys: [&str; 4]) -> [String; 4] {
    keys.map(|key| {
      app
        .world()
        .resource::<Status>()
        .get(key)
        .unwrap_or_default()
        .into()
    })
  }

  #[test]
  fn catching_the_opening_shuttle() {
    let mut app = app();

    for _ in 0..100 {
      if app.world().resource::<Status>().get("due") == Some("left") {
        break;
      }

      app.update();
    }

    let beat = app.world().resource::<Warp>().beat;

    app.insert_resource(Controls {
      turn: Some(Direction::Left),
      ..default()
    });

    app.update();

    assert_eq!(
      (
        (beat * 10.0).floor(),
        status(&app, ["due", "rows", "score", "tangles"]),
      ),
      (24.0, ["none", "1", "10", "0"].map(String::from)),
    );
  }

  #[test]
  fn idling_into_a_tangle() {
    let mut app = app();

    for _ in 0..400 {
      if *app.world().resource::<State<Phase>>().get() == Phase::Over {
        break;
      }

      app.update();
    }

    let over = (
      app.world().resource::<Warp>().beat.floor(),
      app.world().resource::<Outcome>().0.clone(),
      status(&app, ["due", "rows", "score", "tangles"]),
    );

    start(&mut app);

    assert_eq!(
      (over, status(&app, ["due", "rows", "score", "tangles"])),
      (
        (
          9.0,
          "TANGLED".into(),
          ["none", "0", "0", "3"].map(String::from),
        ),
        ["none", "0", "0", "0"].map(String::from),
      ),
    );
  }

  #[test]
  fn pressing_with_nothing_due() {
    let mut app = app();

    app.insert_resource(Controls {
      turn: Some(Direction::Up),
      ..default()
    });

    app.update();

    assert_eq!(
      status(&app, ["due", "rows", "score", "tangles"]),
      ["none", "0", "0", "1"].map(String::from),
    );
  }

  #[test]
  fn reset() {
    let mut world = World::new();

    world.insert_resource(Scarf(vec![Ink::Cherry]));

    world.insert_resource(Tally {
      rows: 1,
      score: 10,
      streak: 1,
      tangles: 3,
    });

    world.insert_resource(Warp {
      beat: 9.0,
      next: [Some(12.0); 4],
    });

    let knot = world
      .spawn(Knot {
        open: true,
        turn: 9.0,
      })
      .id();

    world.spawn(Shuttle {
      arrival: 9.0,
      lane: Lane::ALL[0],
      reverse: false,
    });

    world.run_system_once(Loom::reset).unwrap();

    let shuttles = world.query::<&Shuttle>().iter(&world).count();

    assert_eq!(
      (
        world.get::<Knot>(knot).unwrap(),
        world.resource::<Scarf>(),
        world.resource::<Tally>(),
        world.resource::<Warp>(),
        shuttles,
      ),
      (
        &Knot::default(),
        &Scarf::default(),
        &Tally::default(),
        &Warp::default(),
        0,
      ),
    );
  }
}
