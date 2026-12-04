use super::*;

#[derive(Clone, Copy, Debug, Default, PartialEq, Resource)]
pub(crate) struct Round {
  pub(crate) fish: u32,
  pub(crate) score: u32,
}

impl Round {
  const POINTS: u32 = 10;

  pub(crate) fn bank(&mut self, combo: u32) -> u32 {
    let points = Self::POINTS * (combo + 1);

    self.fish += 1;
    self.score += points;

    points
  }

  pub(crate) fn bonus(self) -> u32 {
    self.score - Self::POINTS * self.fish
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn bank() {
    let mut round = Round::default();

    assert_eq!(
      (round.bank(0), round.bank(2), round, round.bonus()),
      (10, 30, Round { fish: 2, score: 40 }, 20),
    );
  }
}
