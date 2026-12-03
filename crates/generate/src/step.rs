use super::*;

#[derive(Serialize)]
pub(crate) struct Step {
  pub(crate) goal: Option<&'static str>,
  pub(crate) text: &'static str,
}
