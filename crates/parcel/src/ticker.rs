use super::*;

#[derive(Component)]
pub(crate) struct Ticker;

impl Ticker {
  pub(crate) const MOTTO: &str = "SORT BY SHAPE";

  pub(crate) fn show(
    memo: Res<Memo>,
    mut label: Single<&mut Label, With<Ticker>>,
  ) {
    let (ink, text) = memo.landed.map_or_else(
      || (Ink::Slate, Self::MOTTO.into()),
      |order| (Ink::Gold, order.notice()),
    );

    if label.text != text {
      label.ink = ink;
      label.text = text;
    }
  }
}

#[cfg(test)]
mod tests {
  use {super::*, bevy::ecs::system::RunSystemOnce};

  #[test]
  fn show() {
    #[track_caller]
    fn case(landed: Option<Order>, expected: (Ink, &str)) {
      let mut world = World::new();

      world.insert_resource(Memo {
        landed,
        ..default()
      });

      let ticker = world.spawn((Ticker, Label::new("foo", Ink::Bone, 1))).id();

      world.run_system_once(Ticker::show).unwrap();

      let label = world.get::<Label>(ticker).unwrap();

      assert_eq!((label.ink, label.text.as_str()), expected);
    }

    case(None, (Ink::Slate, "SORT BY SHAPE"));
    case(
      Some(Order::Ticking),
      (Ink::Gold, "MEMO: CLOCKS GO OPPOSITE"),
    );
  }
}
