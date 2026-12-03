use super::*;

#[derive(Debug, Default, PartialEq, Resource)]
pub struct Save {
  pub(crate) fresh: bool,
  values: BTreeMap<String, String>,
}

impl Save {
  #[cfg(target_arch = "wasm32")]
  pub(crate) fn flush(game: Res<Game>, save: Res<Save>) {
    let Some(storage) = Self::storage() else {
      return;
    };

    for (key, value) in &save.values {
      storage
        .set_item(&format!("arcade.{}.{key}", game.slug), value)
        .ok();
    }
  }

  #[must_use]
  pub fn get(&self, key: &str) -> Option<&str> {
    self.values.get(key).map(String::as_str)
  }

  #[must_use]
  pub fn number(&self, key: &str) -> u32 {
    self
      .get(key)
      .and_then(|value| value.parse::<u32>().ok())
      .unwrap_or_default()
  }

  pub(crate) fn open(slug: &str) -> Self {
    Self {
      fresh: false,
      values: Self::stored(slug),
    }
  }

  pub(crate) fn record(status: Res<Status>, mut save: ResMut<Save>) {
    let score = status
      .get("score")
      .and_then(|score| score.parse::<u32>().ok())
      .unwrap_or_default();

    let plays = save.number("plays") + 1;

    save.set("plays", plays);

    save.fresh = score > save.number("best");

    if save.fresh {
      save.set("best", score);
    }
  }

  pub(crate) fn report(save: Res<Save>, mut status: ResMut<Status>) {
    status.set("best", save.number("best"));
    status.set("plays", save.number("plays"));
  }

  pub fn set(&mut self, key: &str, value: impl ToString) {
    self.values.insert(key.into(), value.to_string());
  }

  #[cfg(target_arch = "wasm32")]
  pub(crate) fn storage() -> Option<web_sys::Storage> {
    web_sys::window()?.local_storage().ok().flatten()
  }

  #[cfg(not(target_arch = "wasm32"))]
  fn stored(_slug: &str) -> BTreeMap<String, String> {
    BTreeMap::new()
  }

  #[cfg(target_arch = "wasm32")]
  fn stored(slug: &str) -> BTreeMap<String, String> {
    let Some(storage) = Self::storage() else {
      return BTreeMap::new();
    };

    let prefix = format!("arcade.{slug}.");

    (0..storage.length().unwrap_or_default())
      .filter_map(|index| storage.key(index).ok().flatten())
      .filter_map(|name| {
        let key = name.strip_prefix(&prefix)?.to_owned();
        let value = storage.get_item(&name).ok().flatten()?;
        Some((key, value))
      })
      .collect()
  }
}

#[cfg(test)]
mod tests {
  use {super::*, bevy::ecs::system::RunSystemOnce};

  #[test]
  fn numbers() {
    let mut save = Save::open("foo");

    save.set("bar", 7);
    save.set("baz", "bob");

    assert_eq!(
      (
        save.get("bar"),
        save.number("bar"),
        save.number("baz"),
        save.number("foo"),
      ),
      (Some("7"), 7, 0, 0),
    );
  }

  #[test]
  fn record() {
    #[track_caller]
    fn case(score: &str, expected: (bool, u32, u32)) {
      let mut world = World::new();

      let mut save = Save::default();
      save.set("best", 50);
      save.set("plays", 2);

      let mut status = Status::default();
      status.set("score", score);

      world.insert_resource(save);
      world.insert_resource(status);

      world.run_system_once(Save::record).unwrap();

      let save = world.resource::<Save>();

      assert_eq!(
        (save.fresh, save.number("best"), save.number("plays")),
        expected,
      );
    }

    case("40", (false, 50, 3));
    case("50", (false, 50, 3));
    case("60", (true, 60, 3));
    case("foo", (false, 50, 3));
  }

  #[test]
  fn report() {
    let mut world = World::new();

    let mut save = Save::default();
    save.set("best", 50);

    world.insert_resource(save);
    world.init_resource::<Status>();

    world.run_system_once(Save::report).unwrap();

    let status = world.resource::<Status>();

    assert_eq!(
      (status.get("best"), status.get("plays")),
      (Some("50"), Some("0")),
    );
  }
}
