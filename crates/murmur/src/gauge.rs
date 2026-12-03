use super::*;

#[derive(Component)]
pub(crate) struct Gauge;

impl Gauge {
  pub(crate) fn sync(
    scatter: Res<Scatter>,
    mut gauge: Single<&mut Label, With<Gauge>>,
  ) {
    let pips = scatter.pips();

    let text = Self::text(pips);

    if gauge.text != text {
      gauge.ink = if pips == Scatter::PIPS {
        Ink::Gold
      } else {
        Ink::Slate
      };

      gauge.text = text;
    }
  }

  pub(crate) fn text(pips: usize) -> String {
    format!(
      "SCATTER {}{}",
      "+".repeat(pips),
      "-".repeat(Scatter::PIPS.saturating_sub(pips)),
    )
  }
}

#[cfg(test)]
mod tests {
  use {super::*, bevy::ecs::system::RunSystemOnce};

  #[test]
  fn sync() {
    #[track_caller]
    fn case(elapsed: u64, expected: (&str, Ink)) {
      let mut world = World::new();

      let mut scatter = Scatter::default();
      scatter.cooldown.reset();
      scatter.cooldown.tick(Duration::from_millis(elapsed));

      world.insert_resource(scatter);

      let gauge = world.spawn((Gauge, Label::new("foo", Ink::Bone, 1))).id();

      world.run_system_once(Gauge::sync).unwrap();

      let label = world.get::<Label>(gauge).unwrap();

      assert_eq!((label.text.as_str(), label.ink), expected);
    }

    case(0, ("SCATTER ----", Ink::Slate));
    case(2500, ("SCATTER ++--", Ink::Slate));
    case(4000, ("SCATTER ++++", Ink::Gold));
  }
}
