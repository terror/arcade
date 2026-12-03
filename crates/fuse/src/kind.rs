#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub(crate) enum Kind {
  Dud,
  Fork,
  Plain,
  Starter,
}
