use super::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Goal {
  Above(&'static str, u32),
  Changed(&'static str),
  Gain(&'static str, u32),
  Used,
  Wait(f32),
}

impl Goal {
  #[must_use]
  pub fn key(self) -> Option<&'static str> {
    match self {
      Self::Above(key, _) | Self::Changed(key) | Self::Gain(key, _) => {
        Some(key)
      }
      Self::Used | Self::Wait(_) => None,
    }
  }

  pub(crate) fn met(
    self,
    status: &Status,
    baseline: Option<&str>,
    clock: f32,
  ) -> bool {
    match self {
      Self::Above(key, floor) => Self::number(status.get(key)) > floor,
      Self::Changed(key) => status.get(key) != baseline,
      Self::Gain(..) => self
        .progress(status, baseline)
        .is_some_and(|(gained, target)| gained >= target),
      Self::Used => true,
      Self::Wait(seconds) => clock >= seconds,
    }
  }

  fn number(value: Option<&str>) -> u32 {
    value
      .and_then(|value| value.parse::<u32>().ok())
      .unwrap_or_default()
  }

  pub(crate) fn progress(
    self,
    status: &Status,
    baseline: Option<&str>,
  ) -> Option<(u32, u32)> {
    match self {
      Self::Gain(key, target) => Some((
        Self::number(status.get(key))
          .saturating_sub(Self::number(baseline))
          .min(target),
        target,
      )),
      _ => None,
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn met() {
    #[track_caller]
    fn case(goal: Goal, expected: (Option<&str>, bool, Option<(u32, u32)>)) {
      let mut status = Status::default();
      status.set("foo", 3);

      assert_eq!(
        (
          goal.key(),
          goal.met(&status, Some("2"), 3.0),
          goal.progress(&status, Some("2")),
        ),
        expected,
      );
    }

    case(Goal::Above("foo", 2), (Some("foo"), true, None));
    case(Goal::Above("foo", 3), (Some("foo"), false, None));
    case(Goal::Above("bar", 0), (Some("bar"), false, None));
    case(Goal::Changed("foo"), (Some("foo"), true, None));
    case(Goal::Changed("bar"), (Some("bar"), true, None));
    case(Goal::Gain("foo", 1), (Some("foo"), true, Some((1, 1))));
    case(Goal::Gain("foo", 2), (Some("foo"), false, Some((1, 2))));
    case(Goal::Gain("bar", 1), (Some("bar"), false, Some((0, 1))));
    case(Goal::Used, (None, true, None));
    case(Goal::Wait(3.0), (None, true, None));
    case(Goal::Wait(4.0), (None, false, None));
  }
}
