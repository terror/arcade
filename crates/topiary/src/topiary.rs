use super::*;

pub(crate) struct Topiary;

impl Topiary {
  fn reset(
    clippings: Query<Entity, With<Lifetime>>,
    mut clock: ResMut<Clock>,
    mut commands: Commands,
    mut hedge: ResMut<Hedge>,
    mut round: ResMut<Round>,
  ) {
    *clock = Clock::default();
    *hedge = Hedge::default();
    *round = Round::default();

    for clipping in &clippings {
      commands.entity(clipping).despawn();
    }
  }
}

impl Plugin for Topiary {
  fn build(&self, app: &mut App) {
    app
      .init_resource::<Clock>()
      .init_resource::<Hedge>()
      .init_resource::<Round>()
      .add_systems(Startup, Garden::setup)
      .add_systems(OnEnter(Phase::Playing), (Self::reset, Shears::reset))
      .add_systems(
        FixedUpdate,
        (
          Round::advance,
          Shears::steer,
          (Shears::snip, Hedge::sprout, Hedge::bloom, Round::judge)
            .chain()
            .run_if(Round::trimming),
          Snail::crawl,
        )
          .chain()
          .run_if(in_state(Phase::Playing)),
      )
      .add_systems(
        Update,
        (
          Hedge::draw.run_if(resource_changed::<Hedge>),
          Hud::sync,
          Plaque::write.run_if(resource_changed::<Round>),
          Shears::grip.run_if(in_state(Phase::Playing)),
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

  fn app() -> App {
    let mut app = App::new();

    app
      .add_plugins(StatesPlugin)
      .init_state::<Phase>()
      .insert_resource(Rng::new(1))
      .init_resource::<Assets<Image>>()
      .init_resource::<Controls>()
      .init_resource::<Outcome>()
      .init_resource::<Shake>()
      .init_resource::<Status>()
      .init_resource::<Time>()
      .init_resource::<Time<Virtual>>()
      .add_plugins(Topiary);

    app.update();

    start(&mut app);

    app
  }

  fn over(world: &World) -> bool {
    matches!(
      world.resource::<NextState<Phase>>(),
      NextState::Pending(Phase::Over),
    )
  }

  fn play(app: &mut App, done: fn(&World) -> bool) -> u32 {
    let ticks = (1..=20_000)
      .find(|_| {
        app
          .world_mut()
          .resource_mut::<Time>()
          .advance_by(Duration::from_nanos(8_333_333));

        app.world_mut().run_schedule(FixedUpdate);

        done(app.world())
      })
      .unwrap_or_default();

    app.update();

    ticks
  }

  fn start(app: &mut App) {
    app
      .world_mut()
      .resource_mut::<NextState<Phase>>()
      .set(Phase::Playing);

    app.update();
  }

  fn status(app: &App) -> [String; 9] {
    [
      "blossoms", "leaves", "match", "phase", "round", "score", "snips",
      "strikes", "time",
    ]
    .map(|key| {
      if key == "phase" {
        app.world().resource::<State<Phase>>().get().to_string()
      } else {
        app
          .world()
          .resource::<Status>()
          .get(key)
          .unwrap_or_default()
          .into()
      }
    })
  }

  #[test]
  fn holding_space_snips_the_opening_stray() {
    let mut app = app();

    app.insert_resource(Controls {
      held: true,
      ..default()
    });

    assert_eq!(
      (
        play(&mut app, |world| world.resource::<Round>().snips > 0),
        status(&app),
      ),
      (
        1,
        ["0", "223", "14", "playing", "1", "0", "1", "0", "15"].map(Into::into)
      ),
    );
  }

  #[test]
  fn idling_is_sacked_and_restarts() {
    let mut app = app();

    assert_eq!(
      status(&app),
      ["0", "224", "13", "playing", "1", "0", "0", "0", "15"],
    );

    assert_eq!(
      (
        play(&mut app, |world| world.resource::<Round>().strikes == 1),
        status(&app),
      ),
      (
        1801,
        ["3", "274", "0", "playing", "1", "0", "0", "1", "0"].map(Into::into)
      ),
    );

    assert_eq!(
      (
        play(&mut app, over),
        app.world().resource::<Outcome>().0.as_str(),
        status(&app)[2..].to_vec(),
      ),
      (
        2401,
        "SACKED",
        ["0", "over", "2", "0", "0", "2", "0"]
          .map(Into::into)
          .to_vec(),
      ),
    );

    start(&mut app);

    assert_eq!(
      status(&app),
      ["0", "224", "13", "playing", "1", "0", "0", "0", "15"],
    );
  }

  #[test]
  fn pointing_snips_under_the_pointer() {
    let mut app = app();

    app.insert_resource(Controls {
      held: true,
      pointer: Some(Vec2::new(0.0, -36.0)),
      ..default()
    });

    app.update();

    assert_eq!(
      (
        play(&mut app, |world| world.resource::<Round>().snips > 0),
        status(&app),
      ),
      (
        1,
        ["0", "220", "16", "playing", "1", "0", "4", "0", "15"].map(Into::into)
      ),
    );
  }

  #[test]
  fn reset() {
    let mut world = World::new();

    let mut clock = Clock::default();

    clock.snail.tick(Duration::from_secs(9));

    world.insert_resource(Round {
      number: 3,
      score: 70,
      shape: Shape::Teapot,
      snips: 8,
      strikes: 1,
      verdict: Some(70),
    });

    world.insert_resource(clock);
    world.insert_resource(Hedge::new(Shape::Teapot));
    world.spawn(Lifetime::new(1.0));

    world.run_system_once(Topiary::reset).unwrap();

    let clippings = world.query::<&Lifetime>().iter(&world).count();

    assert_eq!(
      (
        world.resource::<Clock>(),
        world.resource::<Hedge>(),
        world.resource::<Round>(),
        clippings,
      ),
      (&Clock::default(), &Hedge::default(), &Round::default(), 0),
    );
  }

  #[test]
  fn sweeping_right_snips_a_row() {
    let mut app = app();

    app.insert_resource(Controls {
      axis: Vec2::X,
      held: true,
      ..default()
    });

    play(&mut app, |world| {
      world.resource::<Time>().elapsed_secs() >= 0.5
    });

    assert_eq!(
      status(&app),
      ["0", "215", "20", "playing", "1", "0", "9", "0", "15"],
    );
  }
}
