use super::*;

pub struct Screen;

impl Screen {
  pub const BAND: i16 = 112;

  pub const CANVAS: &str = "#arcade";

  pub const EDGE: f32 = 100.0;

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
