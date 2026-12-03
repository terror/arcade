use super::*;

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub(crate) enum Face {
  Burp,
  Chomp,
  Gaze,
  Glance,
}

impl Face {
  pub(crate) const ALL: [Self; 4] =
    [Self::Burp, Self::Chomp, Self::Gaze, Self::Glance];

  fn art(self) -> &'static str {
    match self {
      Self::Burp => {
        "
        .mmm................mmm.
        mmmm5000000000000005mmmm
        mhmm5500000000000055mmmm
        mhmm50000eeeeee00005mmmm
        mhmm55000eeeeee00055mmmm
        mhmm00000eeeeee00000mmmm
        mhmmmmmmmmmmmmmmmmmmmmms
        mhmm0mm0mmmmmmmm0mm0mmms
        mmmmm00mmmmmmmmmm00mmmms
        mmmmm00mmmmmmmmmm00mmmms
        mmmm0mm0mmmmmmmm0mm0mmss
        mmmmmmmmmmmmmmmmmmmmmmss
        .mmmmmmmmmmmmmmmmmmmsss.
        ..sssss..........sssss..
        "
      }
      Self::Chomp => {
        "
        .mmm................mmm.
        mmmmmmmmmmmmmmmmmmmmmmmm
        mhmm5m5m5m5m5m5m5m5mmmmm
        mhmmm5m5m5m5m5m5m5m5mmmm
        mhmmmmmmmmmmmmmmmmmmmmmm
        mhmmmmmmmmmmmmmmmmmmmmmm
        mhmmmmmmmmmmmmmmmmmmmmms
        mhmmmmmmmmmmmmmmmmmmmmms
        mmmmm00mmmmmmmmmm00mmmms
        mmmm0mm0mmmmmmmm0mm0mmms
        mmmmmmmmmmmmmmmmmmmmmmss
        mmmmmmmmmmmmmmmmmmmmmmss
        .mmmmmmmmmmmmmmmmmmmsss.
        ..sssss..........sssss..
        "
      }
      Self::Gaze => {
        "
        .mmm................mmm.
        mmmm5000000000000005mmmm
        mhmm5500000000000055mmmm
        mhmm5000000000000005mmmm
        mhmm5500000000000055mmmm
        mhmm00000eeeeee00000mmmm
        mhmmmmmmmmmmmmmmmmmmmmms
        mhmm5555mmmmmmmm5555mmms
        mmmm0055mmmmmmmm0055mmms
        mmmm0055mmmmmmmm0055mmms
        mmmm5555mmmmmmmm5555mmss
        mmmmmmmmmmmmmmmmmmmmmmss
        .mmmmmmmmmmmmmmmmmmmsss.
        ..sssss..........sssss..
        "
      }
      Self::Glance => {
        "
        .mmm................mmm.
        mmmm5000000000000005mmmm
        mhmm5500000000000055mmmm
        mhmm5000000000000005mmmm
        mhmm5500000000000055mmmm
        mhmm00000eeeeee00000mmmm
        mhmmmmmmmmmmmmmmmmmmmmms
        mhmm5555mmmmmmmm5555mmms
        mmmm5500mmmmmmmm5500mmms
        mmmm5500mmmmmmmm5500mmms
        mmmm5555mmmmmmmm5555mmss
        mmmmmmmmmmmmmmmmmmmmmmss
        .mmmmmmmmmmmmmmmmmmmsss.
        ..sssss..........sssss..
        "
      }
    }
  }

  pub(crate) fn bitmap(self, ink: Ink) -> Result<Bitmap> {
    Skin::tint(self.art(), ink)
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn bitmap() {
    assert_eq!(
      Face::ALL.map(|face| face.bitmap(Ink::Gold).unwrap().size()),
      [Vec2::new(24.0, 14.0); 4],
    );
  }
}
