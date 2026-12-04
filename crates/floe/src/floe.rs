use super::*;

pub(crate) struct Floe;

impl Floe {
  fn reset(
    transients: Query<Entity, With<Transient>>,
    mut commands: Commands,
    mut ice: ResMut<Ice>,
    mut round: ResMut<Round>,
    mut shoal: ResMut<Shoal>,
    mut thaw: ResMut<Thaw>,
  ) {
    *ice = Ice::default();
    *round = Round::default();
    *shoal = Shoal::default();
    *thaw = Thaw::default();

    for transient in &transients {
      commands.entity(transient).despawn();
    }
  }
}

impl Plugin for Floe {
  fn build(&self, app: &mut App) {
    app
      .init_resource::<Ice>()
      .init_resource::<Round>()
      .init_resource::<Shoal>()
      .init_resource::<Thaw>()
      .add_systems(Startup, (Sea::setup, Shoal::stock).chain())
      .add_systems(
        OnEnter(Phase::Playing),
        (Self::reset, Orca::reset, Penguin::reset, Shoal::stock).chain(),
      )
      .add_systems(
        FixedUpdate,
        (
          Penguin::steer.before(Motion),
          (
            Penguin::track,
            Shoal::catch,
            Shoal::sink.run_if(resource_changed::<Ice>),
            Shoal::flop,
            Thaw::tick,
            Orca::hunt,
            Penguin::drown,
          )
            .chain()
            .after(Motion),
        )
          .run_if(in_state(Phase::Playing)),
      )
      .add_systems(
        Update,
        (
          Fish::dress,
          Hud::sync,
          Ice::draw.run_if(resource_changed::<Ice>),
          (Penguin::dash, Penguin::pose, Penguin::scout)
            .run_if(in_state(Phase::Playing)),
        ),
      );
  }
}

#[cfg(test)]
mod tests {
  use {super::*, bevy::state::app::StatesPlugin, std::time::Duration};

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
      .init_resource::<Time<Virtual>>()
      .add_plugins(Floe)
      .add_systems(
        FixedUpdate,
        integrate.in_set(Motion).run_if(in_state(Phase::Playing)),
      );

    app.update();

    start(&mut app);

    app
  }

  fn integrate(
    mut bodies: Query<(&mut Body, &mut Transform)>,
    time: Res<Time>,
  ) {
    let delta = time.delta_secs();

    for (mut body, mut transform) in &mut bodies {
      let velocity = (body.velocity + body.acceleration * delta)
        * (1.0 - body.drag * delta).max(0.0);

      body.velocity = velocity;
      transform.translation += (velocity * delta).extend(0.0);
    }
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

  fn status(app: &App) -> [String; 8] {
    [
      "cracked", "fish", "holes", "phase", "score", "speed", "thaw", "x",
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
  fn idling_melts_the_floe() {
    let mut app = app(Controls::default());

    assert_eq!(
      (
        play(&mut app, over),
        app.world().resource::<Ice>().ring,
        app.world().resource::<Outcome>().0.as_str(),
      ),
      (12674, 7, "GAME OVER"),
    );

    assert_eq!(status(&app), ["0", "0", "0", "over", "0", "0", "15", "0"]);
  }

  #[test]
  fn pointing_right_eats_the_first_fish() {
    let mut app = app(Controls {
      pointer: Some(Vec2::new(60.0, 0.3)),
      ..default()
    });

    play(&mut app, |world| world.resource::<Round>().fish == 1);

    assert_eq!(
      status(&app),
      ["3", "1", "0", "playing", "10", "54", "15", "40"]
    );

    play(&mut app, |world| {
      world.resource::<Time>().elapsed_secs() >= 10.0
    });

    assert_eq!(
      status(&app),
      ["5", "1", "0", "playing", "10", "0", "6", "60"]
    );
  }

  #[test]
  fn skating_right_cracks_eats_drowns_and_restarts() {
    let mut app = app(Controls {
      axis: Vec2::X,
      ..default()
    });

    assert_eq!(
      status(&app),
      ["0", "0", "0", "playing", "0", "0", "15", "0"]
    );

    play(&mut app, |world| world.resource::<Round>().fish == 1);

    assert_eq!(
      status(&app),
      ["3", "1", "0", "playing", "10", "81", "15", "40"]
    );

    play(&mut app, over);

    assert_eq!(
      status(&app),
      ["11", "1", "0", "over", "10", "0", "13", "127"]
    );

    app.insert_resource(Controls::default());

    start(&mut app);

    assert_eq!(
      status(&app),
      ["0", "0", "0", "playing", "0", "0", "15", "0"]
    );

    assert_eq!(
      (
        app.world().resource::<Shoal>().0.elapsed_secs(),
        app
          .world_mut()
          .query::<&Transient>()
          .iter(app.world())
          .count(),
      ),
      (0.0, 2),
    );
  }
}
