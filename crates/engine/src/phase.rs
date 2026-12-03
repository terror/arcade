use super::*;

#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq, States)]
pub enum Phase {
  Over,
  Playing,
  #[default]
  Title,
}

impl Phase {
  pub(crate) fn advance(
    controls: Res<Controls>,
    time: Res<Time<Real>>,
    mut next: ResMut<NextState<Phase>>,
    mut rng: ResMut<Rng>,
  ) {
    if controls.tap {
      *rng = Rng::new(time.elapsed().subsec_nanos());
      next.set(Self::Playing);
    }
  }

  pub(crate) fn pause(
    controls: Res<Controls>,
    mut commands: Commands,
    mut status: ResMut<Status>,
    mut time: ResMut<Time<Virtual>>,
  ) {
    if controls.pause {
      commands.spawn(Sound::Tick);
      time.toggle();
      status.set("paused", time.is_paused());
    }
  }

  pub(crate) fn report(phase: Res<State<Phase>>, mut status: ResMut<Status>) {
    status.set("phase", phase.get());
  }
}

impl Display for Phase {
  fn fmt(&self, f: &mut Formatter) -> fmt::Result {
    write!(f, "{}", format!("{self:?}").to_lowercase())
  }
}

#[cfg(test)]
mod tests {
  use {super::*, bevy::state::app::StatesPlugin};

  fn app() -> App {
    let mut app = App::new();

    app
      .add_plugins((MinimalPlugins, StatesPlugin))
      .init_state::<Phase>()
      .insert_resource(Rng::new(1))
      .init_resource::<Status>()
      .add_systems(
        Update,
        (
          Phase::advance.run_if(not(in_state(Phase::Playing))),
          Phase::pause.run_if(in_state(Phase::Playing)),
          Phase::report.run_if(state_changed::<Phase>),
        ),
      );

    app
  }

  fn press(app: &mut App, controls: Controls) {
    app.insert_resource(controls);
    app.update();
    app.insert_resource(Controls::default());
    app.update();
  }

  #[test]
  fn tap_starts_game() {
    let mut app = app();

    press(&mut app, Controls::default());

    assert_eq!(*app.world().resource::<State<Phase>>().get(), Phase::Title);

    press(
      &mut app,
      Controls {
        tap: true,
        ..default()
      },
    );

    assert_eq!(
      *app.world().resource::<State<Phase>>().get(),
      Phase::Playing
    );

    assert_eq!(
      app.world().resource::<Status>().get("phase"),
      Some("playing")
    );
  }

  #[test]
  fn pause_toggles_virtual_time() {
    #[track_caller]
    fn case(app: &mut App, expected: (bool, usize)) {
      press(
        app,
        Controls {
          pause: true,
          ..default()
        },
      );

      let world = app.world_mut();

      let ticks = world
        .query::<&Sound>()
        .iter(world)
        .filter(|sound| **sound == Sound::Tick)
        .count();

      assert_eq!(
        (
          world.resource::<Time<Virtual>>().is_paused(),
          world.resource::<Status>().get("paused"),
          ticks,
        ),
        (
          expected.0,
          Some(expected.0.to_string().as_str()),
          expected.1
        ),
      );
    }

    let mut app = app();

    app.insert_state(Phase::Playing);

    case(&mut app, (true, 1));
    case(&mut app, (false, 2));
  }
}
