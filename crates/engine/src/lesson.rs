use super::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lesson {
  pub cue: Cue,
  pub goal: Goal,
  pub spot: &'static str,
  pub text: &'static str,
}
