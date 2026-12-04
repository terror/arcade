use super::*;

pub(crate) struct Nimbus;

impl Nimbus {
  fn reset(
    cloud: Single<&mut Transform, With<Cloud>>,
    transients: Query<Entity, With<Transient>>,
    mut commands: Commands,
    mut garden: ResMut<Garden>,
    mut round: ResMut<Round>,
    mut tank: ResMut<Tank>,
  ) {
    let mut cloud = cloud.into_inner();

    cloud.translation.x = 0.0;
    *garden = Garden::default();
    *round = Round::default();
    *tank = Tank::default();

    for transient in &transients {
      commands.entity(transient).despawn();
    }
  }
}

impl Plugin for Nimbus {
  fn build(&self, app: &mut App) {
    app
      .init_resource::<Garden>()
      .init_resource::<Round>()
      .init_resource::<Tank>()
      .add_systems(Startup, Sill::setup)
      .add_systems(OnEnter(Phase::Playing), Self::reset)
      .add_systems(
        FixedUpdate,
        (
          Cloud::drift,
          Tank::pour,
          Droplet::fall,
          Garden::tend,
          Garden::swap,
          Garden::judge,
        )
          .chain()
          .after(Motion)
          .run_if(in_state(Phase::Playing)),
      )
      .add_systems(
        Update,
        (Cloud::face, Garden::draw, Hud::sync, Tank::beckon),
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

  fn app(controls: Controls) -> App {
    let mut app = App::new();

    app
      .add_plugins(StatesPlugin)
      .init_state::<Phase>()
      .insert_resource(controls)
      .insert_resource(Rng::new(1))
      .init_resource::<Assets<Image>>()
      .init_resource::<Outcome>()
      .init_resource::<Shake>()
      .init_resource::<Status>()
      .init_resource::<Time>()
      .add_plugins(Nimbus)
      .add_systems(
        FixedUpdate,
        integrate.in_set(Motion).run_if(in_state(Phase::Playing)),
      );

    app.update();

    start(&mut app);

    app
  }

  fn integrate(mut bodies: Query<(&Body, &mut Transform)>, time: Res<Time>) {
    for (body, mut transform) in &mut bodies {
      transform.translation += (body.velocity * time.delta_secs()).extend(0.0);
    }
  }

  fn over(world: &World) -> bool {
    matches!(
      world.resource::<NextState<Phase>>(),
      NextState::Pending(Phase::Over),
    )
  }

  fn play(app: &mut App, done: impl Fn(&World) -> bool) -> u32 {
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

  fn status(app: &App) -> [String; 7] {
    ["blooms", "dead", "moist", "phase", "score", "water", "x"].map(|key| {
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

  fn wait(app: &mut App, seconds: f32) {
    let until = app.world().resource::<Time>().elapsed_secs() + seconds;

    play(app, |world| {
      world.resource::<Time>().elapsed_secs() >= until
    });
  }

  #[test]
  fn drifting_right_stops_at_the_wall() {
    let mut app = app(Controls {
      axis: Vec2::X,
      ..default()
    });

    wait(&mut app, 1.0);

    assert_eq!(status(&app), ["0", "0", "48", "playing", "0", "100", "121"]);

    wait(&mut app, 1.0);

    assert_eq!(status(&app), ["0", "0", "46", "playing", "0", "88", "140"]);
  }

  #[test]
  fn idling_parches_the_garden() {
    let mut app = app(Controls::default());

    wait(&mut app, 3.0);

    assert_eq!(status(&app), ["0", "0", "100", "playing", "0", "54", "0"]);

    assert_eq!(
      (
        play(&mut app, over),
        app.world().resource::<Outcome>().0.as_str(),
      ),
      (2887, "PARCHED"),
    );

    assert_eq!(status(&app), ["1", "3", "43", "over", "100", "0", "0"]);

    app.insert_resource(Controls {
      axis: Vec2::NEG_X,
      ..default()
    });

    start(&mut app);

    wait(&mut app, 3.0);

    assert_eq!(
      status(&app),
      ["0", "0", "44", "playing", "0", "100", "-140"]
    );
  }

  #[test]
  fn pointing_at_the_pond_refills() {
    let mut app = app(Controls::default());

    wait(&mut app, 4.0);

    assert_eq!(status(&app), ["0", "0", "100", "playing", "0", "39", "0"]);

    app.insert_resource(Controls {
      pointer: Some(Vec2::new(-140.0, 60.0)),
      ..default()
    });

    wait(&mut app, 4.0);

    assert_eq!(
      status(&app),
      ["0", "0", "92", "playing", "0", "100", "-140"]
    );
  }

  #[test]
  fn reset() {
    let mut world = World::new();

    let mut garden = Garden::default();

    garden.0[0] = Planter::cactus();

    world.insert_resource(garden);

    world.insert_resource(Round {
      blooms: 1,
      score: 100,
      streak: 9,
      swap: 80.0,
      time: 50.0,
    });

    world.insert_resource(Tank {
      drops: 3,
      still: true,
      water: 0.0,
      ..default()
    });

    world.spawn(Droplet::bundle(Vec2::ZERO));

    let cloud = world
      .spawn((Cloud, Transform::from_xyz(50.0, 0.0, 0.0)))
      .id();

    world.run_system_once(Nimbus::reset).unwrap();

    let transients = world.query::<&Transient>().iter(&world).count();

    let tank = world.resource::<Tank>();

    assert_eq!(
      (
        world.get::<Transform>(cloud).unwrap().translation.x,
        world.resource::<Garden>(),
        world.resource::<Round>(),
        (tank.drops, tank.still, tank.water),
        transients,
      ),
      (
        0.0,
        &Garden::default(),
        &Round::default(),
        (0, false, 100.0),
        0,
      ),
    );
  }
}
