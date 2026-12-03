use super::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lesson {
  pub goal: Goal,
  pub text: &'static str,
}
