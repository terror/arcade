#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub(crate) enum Temper {
  Alert,
  Dozing,
  Stirring,
}

impl Temper {
  pub(crate) const ALL: [Self; 3] = [Self::Alert, Self::Dozing, Self::Stirring];
}
