use super::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Goal {
  Above(&'static str, u32),
  Changed(&'static str),
  Wait(f32),
}

impl Goal {
  #[must_use]
  pub fn key(self) -> Option<&'static str> {
    match self {
      Self::Above(key, _) | Self::Changed(key) => Some(key),
      Self::Wait(_) => None,
    }
  }

  pub(crate) fn met(
    self,
    status: &Status,
    baseline: Option<&str>,
    clock: f32,
  ) -> bool {
    match self {
      Self::Above(key, floor) => status
        .get(key)
        .and_then(|value| value.parse::<u32>().ok())
        .is_some_and(|value| value > floor),
      Self::Changed(key) => status.get(key) != baseline,
      Self::Wait(seconds) => clock >= seconds,
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn met() {
    #[track_caller]
    fn case(goal: Goal, expected: (Option<&str>, bool)) {
      let mut status = Status::default();
      status.set("foo", 2);

      assert_eq!((goal.key(), goal.met(&status, Some("2"), 3.0)), expected);
    }

    case(Goal::Above("foo", 1), (Some("foo"), true));
    case(Goal::Above("foo", 2), (Some("foo"), false));
    case(Goal::Above("bar", 0), (Some("bar"), false));
    case(Goal::Changed("foo"), (Some("foo"), false));
    case(Goal::Changed("bar"), (Some("bar"), true));
    case(Goal::Wait(3.0), (None, true));
    case(Goal::Wait(4.0), (None, false));
  }
}
