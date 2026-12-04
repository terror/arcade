use super::*;

#[derive(Debug, Default, PartialEq, Resource)]
pub(crate) struct Score {
  pub(crate) edges: u32,
  pub(crate) left: u8,
  pub(crate) returns: u32,
  pub(crate) right: u8,
}

impl Score {
  pub(crate) const TARGET: u8 = 7;

  pub(crate) fn award(&mut self, side: Side) {
    match side {
      Side::Left => self.left += 1,
      Side::Right => self.right += 1,
    }
  }

  pub(crate) fn get(&self, side: Side) -> u8 {
    match side {
      Side::Left => self.left,
      Side::Right => self.right,
    }
  }

  pub(crate) fn judge(
    score: Res<Score>,
    mut next: ResMut<NextState<Phase>>,
    mut outcome: ResMut<Outcome>,
  ) {
    if let Some(winner) = score.winner() {
      outcome.0 = winner.verdict().into();
      next.set(Phase::Over);
    }
  }

  pub(crate) fn winner(&self) -> Option<Side> {
    [Side::Left, Side::Right]
      .into_iter()
      .find(|side| self.get(*side) >= Self::TARGET)
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn winner() {
    #[track_caller]
    fn case(left: u8, right: u8, expected: Option<Side>) {
      assert_eq!(
        Score {
          left,
          right,
          ..default()
        }
        .winner(),
        expected,
      );
    }

    case(0, 0, None);
    case(6, 6, None);
    case(7, 6, Some(Side::Left));
    case(6, 7, Some(Side::Right));
  }
}
