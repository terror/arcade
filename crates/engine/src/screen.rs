use super::*;

pub struct Screen;

impl Screen {
  pub const CANVAS: &str = "#arcade";

  pub const HEIGHT: u16 = 240;

  pub const WIDTH: u16 = 320;

  pub(crate) fn setup(mut commands: Commands) {
    commands.spawn((
      Camera2d,
      Msaa::Off,
      Projection::Orthographic(OrthographicProjection {
        scaling_mode: ScalingMode::AutoMin {
          min_height: Self::HEIGHT.into(),
          min_width: Self::WIDTH.into(),
        },
        ..OrthographicProjection::default_2d()
      }),
    ));
  }
}
