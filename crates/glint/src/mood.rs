use super::*;

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub(crate) enum Mood {
  Calm,
  Frantic,
  Spent,
  Uneasy,
}

impl Mood {
  pub(crate) const ALL: [Self; 4] =
    [Self::Calm, Self::Frantic, Self::Spent, Self::Uneasy];

  pub(crate) fn period(self) -> f32 {
    match self {
      Self::Calm => 0.6,
      Self::Frantic => 0.1,
      Self::Spent => 1.0,
      Self::Uneasy => 0.3,
    }
  }

  pub(crate) fn pot(self) -> Result<Bitmap> {
    Bitmap::parse(match self {
      Self::Calm => {
        "
        444444444443
        333333333332
        .3303333032.
        .3303333032.
        .3333333332.
        .3330330332.
        ..33300332..
        ..22222222..
        "
      }
      Self::Frantic => {
        "
        eeeeeeeeeee6
        66666666666f
        .655666655f.
        .650666605f.
        .666666666f.
        .666600666f.
        ..6660066f..
        ..ffffffff..
        "
      }
      Self::Spent => {
        "
        333333333332
        222222222221
        .2222222221.
        .2442222441.
        .2222222221.
        .2222442221.
        ..22422421..
        ..11111111..
        "
      }
      Self::Uneasy => {
        "
        888888888887
        777777777776
        .7777777776.
        .7707777076.
        .7777777776.
        .7777777776.
        ..77000076..
        ..66666666..
        "
      }
    })
  }
}
