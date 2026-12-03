use super::*;

#[derive(Serialize)]
pub(crate) struct Control {
  pub(crate) action: &'static str,
  pub(crate) input: &'static str,
}
