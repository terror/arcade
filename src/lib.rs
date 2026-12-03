use {
  bevy::prelude::*,
  engine::{Engine, Game},
  snafu::Snafu,
};

#[cfg(target_arch = "wasm32")]
use wasm_bindgen::prelude::{JsError, wasm_bindgen};

pub use self::error::Error;

mod error;

pub const GAMES: &[Game] = &[
  murmur::GAME,
  fuse::GAME,
  glint::GAME,
  moth::GAME,
  shove::GAME,
  toggle::GAME,
  conker::GAME,
  teeter::GAME,
  topiary::GAME,
  bellhop::GAME,
  muster::GAME,
  floe::GAME,
  loom::GAME,
  nimbus::GAME,
  parcel::GAME,
  tumble::GAME,
  barrage::GAME,
  coil::GAME,
  rubble::GAME,
  rally::GAME,
];

pub type Result<T = (), E = Error> = std::result::Result<T, E>;

pub fn find(slug: &str) -> Result<Game> {
  GAMES
    .iter()
    .copied()
    .find(|game| game.slug == slug)
    .ok_or_else(|| error::UnknownGame { slug }.build())
}

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
pub fn play(slug: &str) -> Result<(), JsError> {
  Ok(run(slug)?)
}

pub fn run(slug: &str) -> Result {
  App::new().add_plugins(Engine(find(slug)?)).run();
  Ok(())
}

#[cfg(test)]
mod tests {
  use {
    super::*,
    engine::{Bitmap, Ink},
  };

  #[test]
  fn find_known_game() {
    for game in GAMES {
      assert_eq!(find(game.slug).unwrap().name, game.name);
    }
  }

  #[test]
  fn lessons_fit_the_card() {
    for game in GAMES {
      assert_ne!((game.slug, game.lessons.len()), (game.slug, 0));

      for lesson in game.lessons {
        assert_eq!(
          (
            game.slug,
            lesson.text.lines().count() <= 2,
            lesson.text.lines().all(|line| {
              line.len() <= 28 && Bitmap::text(line, Ink::Bone).is_ok()
            }),
          ),
          (game.slug, true, true),
        );
      }
    }
  }

  #[test]
  fn find_unknown_game() {
    assert_eq!(find("foo").unwrap_err().to_string(), "unknown game `foo`");
  }
}
