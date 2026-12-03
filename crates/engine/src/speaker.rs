use super::*;

#[derive(Debug, Default, PartialEq, Resource)]
pub(crate) struct Speaker {
  muted: bool,
}

impl Speaker {
  #[cfg(target_arch = "wasm32")]
  const KEY: &str = "arcade.muted";

  #[cfg(not(target_arch = "wasm32"))]
  fn emit(_sound: Sound) {}

  #[cfg(target_arch = "wasm32")]
  fn emit(sound: Sound) {
    Self::synthesize(sound);
  }

  #[cfg(target_arch = "wasm32")]
  pub(crate) fn flush(speaker: Res<Speaker>) {
    if let Some(storage) = Save::storage() {
      storage.set_item(Self::KEY, &speaker.muted.to_string()).ok();
    }
  }

  #[cfg(not(target_arch = "wasm32"))]
  pub(crate) fn open() -> Self {
    Self::default()
  }

  #[cfg(target_arch = "wasm32")]
  pub(crate) fn open() -> Self {
    Self {
      muted: Save::storage()
        .and_then(|storage| storage.get_item(Self::KEY).ok().flatten())
        .is_some_and(|muted| muted == "true"),
    }
  }

  pub(crate) fn over(save: Res<Save>, mut commands: Commands) {
    commands.spawn(if save.fresh {
      Sound::Fanfare
    } else {
      Sound::Fall
    });
  }

  pub(crate) fn play(
    sounds: Query<(Entity, &Sound)>,
    speaker: Res<Speaker>,
    mut commands: Commands,
    mut played: Local<u32>,
    mut status: ResMut<Status>,
  ) {
    let mut cues = BTreeSet::new();

    for (entity, sound) in &sounds {
      commands.entity(entity).despawn();
      cues.insert(*sound);
    }

    if speaker.muted {
      return;
    }

    for sound in cues {
      Self::emit(sound);

      *played += 1;

      status.set("sound", sound);
      status.set("sounds", *played);
    }
  }

  pub(crate) fn report(speaker: Res<Speaker>, mut status: ResMut<Status>) {
    status.set("muted", speaker.muted);
  }

  pub(crate) fn start(mut commands: Commands) {
    commands.spawn(Sound::Start);
  }

  #[cfg(target_arch = "wasm32")]
  fn synthesize(sound: Sound) -> Option<()> {
    use wasm_bindgen::JsCast;

    let window = web_sys::window()?;

    let audio = js_sys::Reflect::get(&window, &"audio".into())
      .ok()?
      .dyn_into::<web_sys::AudioContext>()
      .ok()?;

    let now = audio.current_time();

    for note in sound.notes() {
      let start = now + f64::from(note.start);

      let end = start + f64::from(note.length);

      let oscillator = audio.create_oscillator().ok()?;

      oscillator.set_type(note.wave.into());

      let pitch = oscillator.frequency();

      pitch.set_value_at_time(note.from, start).ok()?;
      pitch.exponential_ramp_to_value_at_time(note.to, end).ok()?;

      let gain = audio.create_gain().ok()?;

      let level = gain.gain();

      level.set_value_at_time(note.wave.level(), start).ok()?;
      level.exponential_ramp_to_value_at_time(0.001, end).ok()?;

      oscillator.connect_with_audio_node(&gain).ok()?;
      gain.connect_with_audio_node(&audio.destination()).ok()?;

      oscillator.start_with_when(start).ok()?;
      oscillator.stop_with_when(end).ok()?;
    }

    Some(())
  }

  pub(crate) fn toggle(
    keys: Res<ButtonInput<KeyCode>>,
    mut speaker: ResMut<Speaker>,
  ) {
    if keys.just_pressed(KeyCode::KeyM) {
      speaker.muted = !speaker.muted;
    }
  }
}

#[cfg(test)]
mod tests {
  use {super::*, bevy::ecs::system::RunSystemOnce};

  #[test]
  fn over() {
    #[track_caller]
    fn case(fresh: bool, expected: Sound) {
      let mut world = World::new();

      let mut save = Save::default();
      save.fresh = fresh;

      world.insert_resource(save);

      world.run_system_once(Speaker::over).unwrap();

      assert_eq!(
        world
          .query::<&Sound>()
          .iter(&world)
          .collect::<Vec<&Sound>>(),
        [&expected],
      );
    }

    case(false, Sound::Fall);
    case(true, Sound::Fanfare);
  }

  #[test]
  fn play() {
    #[track_caller]
    fn case(muted: bool, expected: (Option<&str>, Option<&str>)) {
      let mut world = World::new();

      world.insert_resource(Speaker { muted });
      world.init_resource::<Status>();

      world.spawn(Sound::Zap);
      world.spawn(Sound::Coin);
      world.spawn(Sound::Zap);

      world.run_system_once(Speaker::play).unwrap();

      let remaining = world.query::<&Sound>().iter(&world).count();

      let status = world.resource::<Status>();

      assert_eq!(
        (remaining, status.get("sound"), status.get("sounds")),
        (0, expected.0, expected.1),
      );
    }

    case(false, (Some("zap"), Some("2")));
    case(true, (None, None));
  }

  #[test]
  fn start() {
    let mut world = World::new();

    world.run_system_once(Speaker::start).unwrap();

    assert_eq!(
      world
        .query::<&Sound>()
        .iter(&world)
        .collect::<Vec<&Sound>>(),
      [&Sound::Start],
    );
  }

  #[test]
  fn toggle() {
    let mut world = World::new();

    let mut keys = ButtonInput::<KeyCode>::default();
    keys.press(KeyCode::KeyM);

    world.insert_resource(keys);
    world.init_resource::<Speaker>();
    world.init_resource::<Status>();

    world.run_system_once(Speaker::toggle).unwrap();
    world.run_system_once(Speaker::report).unwrap();

    assert_eq!(
      (
        world.resource::<Speaker>(),
        world.resource::<Status>().get("muted"),
      ),
      (&Speaker { muted: true }, Some("true")),
    );
  }
}
