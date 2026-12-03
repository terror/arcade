use super::*;

#[derive(Component)]
pub(crate) struct Tally(pub(crate) Side);

impl Tally {
  pub(crate) fn sync(
    score: Res<Score>,
    mut tallies: Query<(&Tally, &mut Label)>,
  ) {
    for (tally, mut label) in &mut tallies {
      label.text = score.get(tally.0).to_string();
    }
  }
}
