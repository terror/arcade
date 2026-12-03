use super::*;

#[derive(Component)]
pub(crate) struct Plaque;

impl Plaque {
  pub(crate) fn write(
    round: Res<Round>,
    mut plaque: Single<&mut Label, With<Plaque>>,
  ) {
    let ink = match round.verdict {
      None => Ink::Mist,
      Some(score) if score < Round::PASS => Ink::Cherry,
      Some(_) => Ink::Gold,
    };

    let text = round.caption();

    if plaque.text != text {
      plaque.ink = ink;
      plaque.text = text;
    }
  }
}

#[cfg(test)]
mod tests {
  use {super::*, bevy::ecs::system::RunSystemOnce};

  #[test]
  fn write() {
    #[track_caller]
    fn case(verdict: Option<u8>, expected: (Ink, &str)) {
      let mut world = World::new();

      world.insert_resource(Round {
        verdict,
        ..default()
      });

      let plaque = world.spawn((Plaque, Label::new("FOO", Ink::Bone, 1))).id();

      world.run_system_once(Plaque::write).unwrap();

      let label = world.get::<Label>(plaque).unwrap();

      assert_eq!((label.ink, label.text.as_str()), expected);
    }

    case(None, (Ink::Mist, "COMMISSION 1: SQUARE"));
    case(Some(13), (Ink::Cherry, "DREADFUL! MATCH 13"));
    case(Some(80), (Ink::Gold, "CHARMING! MATCH 80"));
  }
}
