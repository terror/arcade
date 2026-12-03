use super::*;

#[derive(Debug, Default, PartialEq, Resource)]
pub struct Status(BTreeMap<&'static str, String>);

impl Status {
  #[must_use]
  pub fn get(&self, key: &str) -> Option<&str> {
    self.0.get(key).map(String::as_str)
  }

  #[cfg(target_arch = "wasm32")]
  pub(crate) fn publish(status: Res<Status>) -> Result<(), BevyError> {
    let canvas = web_sys::window()
      .and_then(|window| window.document())
      .and_then(|document| {
        document.query_selector(Screen::CANVAS).ok().flatten()
      })
      .ok_or_else(|| error::Canvas.build())?;

    for (key, value) in &status.0 {
      canvas
        .set_attribute(&format!("data-{key}"), value)
        .map_err(|_| error::Publish { key: *key }.build())?;
    }

    Ok(())
  }

  pub fn set(&mut self, key: &'static str, value: impl ToString) {
    self.0.insert(key, value.to_string());
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn set() {
    let mut status = Status::default();
    status.set("foo", 1);
    assert_eq!((status.get("foo"), status.get("bar")), (Some("1"), None));
  }
}
