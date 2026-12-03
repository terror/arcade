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
  rally::GAME,
  rubble::GAME,
  coil::GAME,
  barrage::GAME,
  tumble::GAME,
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
  use super::*;

  #[test]
  fn find_known_game() {
    #[track_caller]
    fn case(slug: &str, expected: &str) {
      assert_eq!(find(slug).unwrap().name, expected);
    }

    case("rally", "Rally");
    case("rubble", "Rubble");
    case("coil", "Coil");
    case("barrage", "Barrage");
    case("tumble", "Tumble");
  }

  #[test]
  fn find_unknown_game() {
    assert_eq!(find("foo").unwrap_err().to_string(), "unknown game `foo`");
  }
}
