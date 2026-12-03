use super::*;

#[derive(Debug, Default, PartialEq, Resource)]
pub struct Controls {
  pub action: bool,
  pub axis: Vec2,
  pub pause: bool,
  pub pointer: Option<Vec2>,
}

impl Controls {
  fn axis(keys: &ButtonInput<KeyCode>, positive: [KeyCode; 2]) -> f32 {
    if keys.any_pressed(positive) { 1.0 } else { 0.0 }
  }

  pub(crate) fn read(
    camera: Single<(&Camera, &GlobalTransform)>,
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    touches: Res<Touches>,
    window: Single<&Window>,
    mut controls: ResMut<Controls>,
  ) {
    let (camera, transform) = *camera;

    let cursor = if mouse.pressed(MouseButton::Left) {
      window.cursor_position()
    } else {
      None
    };

    *controls = Self {
      action: keys.any_just_pressed([KeyCode::Space, KeyCode::Enter])
        || mouse.just_pressed(MouseButton::Left)
        || touches.any_just_pressed(),
      axis: Vec2::new(
        Self::axis(&keys, [KeyCode::KeyD, KeyCode::ArrowRight])
          - Self::axis(&keys, [KeyCode::KeyA, KeyCode::ArrowLeft]),
        Self::axis(&keys, [KeyCode::KeyW, KeyCode::ArrowUp])
          - Self::axis(&keys, [KeyCode::KeyS, KeyCode::ArrowDown]),
      ),
      pause: keys.any_just_pressed([KeyCode::Escape, KeyCode::KeyP]),
      pointer: touches.first_pressed_position().or(cursor).and_then(
        |position| camera.viewport_to_world_2d(transform, position).ok(),
      ),
    };
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn read() {
    let mut app = App::new();

    let mut keys = ButtonInput::<KeyCode>::default();
    keys.press(KeyCode::KeyW);
    keys.press(KeyCode::ArrowLeft);
    keys.press(KeyCode::Space);
    keys.press(KeyCode::Escape);

    app
      .insert_resource(keys)
      .init_resource::<ButtonInput<MouseButton>>()
      .init_resource::<Touches>()
      .init_resource::<Controls>()
      .add_systems(Update, Controls::read);

    app.world_mut().spawn(Window::default());
    app
      .world_mut()
      .spawn((Camera::default(), GlobalTransform::default()));

    app.update();

    assert_eq!(
      *app.world().resource::<Controls>(),
      Controls {
        action: true,
        axis: Vec2::new(-1.0, 1.0),
        pause: true,
        pointer: None,
      },
    );
  }
}
