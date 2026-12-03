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
    if controls.action {
      *rng = Rng::new(time.elapsed().subsec_nanos());
      next.set(Self::Playing);
    }
  }

  pub(crate) fn pause(
    controls: Res<Controls>,
    mut time: ResMut<Time<Virtual>>,
  ) {
    if controls.pause {
      time.toggle();
    }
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
      .add_systems(
        Update,
        (
          Phase::advance.run_if(not(in_state(Phase::Playing))),
          Phase::pause.run_if(in_state(Phase::Playing)),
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
  fn action_starts_game() {
    let mut app = app();

    press(&mut app, Controls::default());

    assert_eq!(*app.world().resource::<State<Phase>>().get(), Phase::Title);

    press(
      &mut app,
      Controls {
        action: true,
        ..default()
      },
    );

    assert_eq!(
      *app.world().resource::<State<Phase>>().get(),
      Phase::Playing
    );
  }

  #[test]
  fn pause_toggles_virtual_time() {
    #[track_caller]
    fn case(app: &mut App, expected: bool) {
      press(
        app,
        Controls {
          pause: true,
          ..default()
        },
      );

      assert_eq!(
        app.world().resource::<Time<Virtual>>().is_paused(),
        expected
      );
    }

    let mut app = app();

    app.insert_state(Phase::Playing);

    case(&mut app, true);
    case(&mut app, false);
  }
}
