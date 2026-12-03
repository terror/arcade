#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Place {
  Car(u8),
  Landing(u8),
}

impl Place {
  pub(crate) fn riding(self) -> bool {
    matches!(self, Self::Car(_))
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn riding() {
    assert_eq!(
      [Place::Car(0), Place::Landing(1)].map(Place::riding),
      [true, false],
    );
  }
}
