use super::*;

#[derive(Component)]
pub(crate) struct Plaque;

impl Plaque {
  pub(crate) fn write(
    round: Res<Round>,
    mut commands: Commands,
    mut plaque: Single<&mut Label, With<Plaque>>,
  ) {
    let (ink, sound) = match round.verdict {
      None => (Ink::Mist, None),
      Some(score) if score < Round::PASS => (Ink::Cherry, Some(Sound::Hurt)),
      Some(_) => (Ink::Gold, Some(Sound::Fanfare)),
    };

    let text = round.caption();

    if plaque.text != text {
      plaque.ink = ink;
      plaque.text = text;

      if let Some(sound) = sound {
        commands.spawn(sound);
      }
    }
  }
}

#[cfg(test)]
mod tests {
  use {super::*, bevy::ecs::system::RunSystemOnce};

  #[test]
  fn write() {
    #[track_caller]
    fn case(verdict: Option<u8>, expected: (Ink, &str, &[Sound])) {
      let mut world = World::new();

      world.insert_resource(Round {
        verdict,
        ..default()
      });

      let plaque = world.spawn((Plaque, Label::new("FOO", Ink::Bone, 1))).id();

      for _ in 0..2 {
        world.run_system_once(Plaque::write).unwrap();
      }

      let sounds = world
        .query::<&Sound>()
        .iter(&world)
        .copied()
        .collect::<Vec<Sound>>();

      let label = world.get::<Label>(plaque).unwrap();

      assert_eq!(
        (label.ink, label.text.as_str(), sounds.as_slice()),
        expected,
      );
    }

    case(None, (Ink::Mist, "COMMISSION 1: SQUARE", &[]));
    case(
      Some(13),
      (Ink::Cherry, "DREADFUL! MATCH 13", &[Sound::Hurt]),
    );
    case(
      Some(80),
      (Ink::Gold, "CHARMING! MATCH 80", &[Sound::Fanfare]),
    );
  }
}
