use super::*;

#[derive(Component)]
pub(crate) struct Blink;

impl Blink {
  pub(crate) fn tick(
    time: Res<Time<Real>>,
    mut query: Query<&mut Visibility, With<Blink>>,
  ) {
    let visibility = if time.elapsed_secs() % 1.0 < 0.6 {
      Visibility::Inherited
    } else {
      Visibility::Hidden
    };

    for mut current in &mut query {
      current.set_if_neq(visibility);
    }
  }
}
