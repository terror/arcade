use super::*;

#[derive(Clone, Copy, Debug, Default, PartialEq, Resource)]
pub(crate) struct Climb {
  pub(crate) bonus: u32,
  pub(crate) carry: f32,
  pub(crate) flights: u32,
  pub(crate) height: u32,
  pub(crate) hops: u32,
}

impl Climb {
  pub(crate) fn rise(&mut self, shift: f32) {
    self.carry += shift;

    while self.carry >= 1.0 {
      self.carry -= 1.0;
      self.height += 1;
    }
  }

  pub(crate) fn score(self) -> u32 {
    self.height + self.bonus
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn rise() {
    let mut climb = Climb {
      bonus: 25,
      ..default()
    };

    climb.rise(0.75);
    climb.rise(2.5);

    assert_eq!(
      (climb, climb.score()),
      (
        Climb {
          bonus: 25,
          carry: 0.25,
          flights: 0,
          height: 3,
          hops: 0,
        },
        28,
      ),
    );
  }
}
