use super::*;

#[derive(Clone, Copy, Component, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum Sound {
  Blip,
  Bounce,
  Chime,
  Coin,
  Fall,
  Fanfare,
  Hurt,
  Jump,
  Pop,
  Slide,
  Start,
  Thud,
  Tick,
  Zap,
}

impl Sound {
  #[must_use]
  pub fn notes(self) -> &'static [Note] {
    match self {
      Self::Blip => const { &[Note::hold(Wave::Square, 0.0, 0.05, 660.0)] },
      Self::Bounce => {
        const { &[Note::sweep(Wave::Triangle, 0.0, 0.07, 220.0, 330.0)] }
      }
      Self::Chime => {
        const {
          &[
            Note::hold(Wave::Triangle, 0.0, 0.12, 784.0),
            Note::hold(Wave::Triangle, 0.08, 0.22, 1175.0),
          ]
        }
      }
      Self::Coin => {
        const {
          &[
            Note::hold(Wave::Square, 0.0, 0.07, 988.0),
            Note::hold(Wave::Square, 0.07, 0.16, 1319.0),
          ]
        }
      }
      Self::Fall => {
        const {
          &[
            Note::hold(Wave::Square, 0.0, 0.14, 392.0),
            Note::hold(Wave::Square, 0.14, 0.14, 330.0),
            Note::hold(Wave::Square, 0.28, 0.14, 262.0),
            Note::sweep(Wave::Square, 0.42, 0.4, 196.0, 98.0),
          ]
        }
      }
      Self::Fanfare => {
        const {
          &[
            Note::hold(Wave::Square, 0.0, 0.1, 523.0),
            Note::hold(Wave::Square, 0.1, 0.1, 659.0),
            Note::hold(Wave::Square, 0.2, 0.1, 784.0),
            Note::hold(Wave::Square, 0.3, 0.4, 1047.0),
          ]
        }
      }
      Self::Hurt => const { &[Note::sweep(Wave::Saw, 0.0, 0.25, 300.0, 80.0)] },
      Self::Jump => {
        const { &[Note::sweep(Wave::Square, 0.0, 0.12, 300.0, 700.0)] }
      }
      Self::Pop => {
        const { &[Note::sweep(Wave::Triangle, 0.0, 0.08, 900.0, 300.0)] }
      }
      Self::Slide => {
        const { &[Note::sweep(Wave::Square, 0.0, 0.14, 700.0, 250.0)] }
      }
      Self::Start => {
        const {
          &[
            Note::hold(Wave::Square, 0.0, 0.08, 262.0),
            Note::hold(Wave::Square, 0.08, 0.08, 392.0),
            Note::hold(Wave::Square, 0.16, 0.16, 523.0),
          ]
        }
      }
      Self::Thud => {
        const { &[Note::sweep(Wave::Triangle, 0.0, 0.18, 140.0, 45.0)] }
      }
      Self::Tick => const { &[Note::hold(Wave::Square, 0.0, 0.03, 1200.0)] },
      Self::Zap => {
        const { &[Note::sweep(Wave::Saw, 0.0, 0.12, 1400.0, 300.0)] }
      }
    }
  }
}

impl Display for Sound {
  fn fmt(&self, f: &mut Formatter) -> fmt::Result {
    write!(f, "{}", format!("{self:?}").to_lowercase())
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn notes() {
    for sound in [
      Sound::Blip,
      Sound::Bounce,
      Sound::Chime,
      Sound::Coin,
      Sound::Fall,
      Sound::Fanfare,
      Sound::Hurt,
      Sound::Jump,
      Sound::Pop,
      Sound::Slide,
      Sound::Start,
      Sound::Thud,
      Sound::Tick,
      Sound::Zap,
    ] {
      assert_ne!((sound, sound.notes().len()), (sound, 0));

      for note in sound.notes() {
        assert_eq!(
          (
            sound,
            note.from >= 40.0 && note.to >= 40.0,
            note.length > 0.0 && note.start + note.length <= 1.0,
          ),
          (sound, true, true),
        );
      }
    }
  }

  #[test]
  fn display() {
    assert_eq!(Sound::Fanfare.to_string(), "fanfare");
  }
}
