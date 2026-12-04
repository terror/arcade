use super::*;

#[derive(Component)]
pub struct Readout {
  key: &'static str,
  title: &'static str,
  width: usize,
}

impl Readout {
  #[must_use]
  pub fn bundle(
    title: &'static str,
    key: &'static str,
    width: usize,
    ink: Ink,
  ) -> impl Bundle {
    let readout = Self { key, title, width };
    let label = Label::new(readout.text(&Status::default()), ink, 1);
    (readout, label)
  }

  pub(crate) fn key(&self) -> &'static str {
    self.key
  }

  pub(crate) fn sync(
    status: Res<Status>,
    mut readouts: Query<(&Readout, &mut Label)>,
  ) {
    for (readout, mut label) in &mut readouts {
      let text = readout.text(&status);

      if label.text != text {
        label.text = text;
      }
    }
  }

  fn text(&self, status: &Status) -> String {
    format!(
      "{} {:0>width$}",
      self.title,
      status.get(self.key).unwrap_or_default(),
      width = self.width,
    )
  }
}

#[cfg(test)]
mod tests {
  use {super::*, bevy::ecs::system::RunSystemOnce};

  #[test]
  fn sync() {
    let mut world = World::new();

    let mut status = Status::default();
    status.set("foo", 42);

    let readouts =
      [("FOO", "foo", 5), ("BAR", "bar", 2)].map(|(title, key, width)| {
        world
          .spawn(Readout::bundle(title, key, width, Ink::Bone))
          .id()
      });

    let text = |world: &World| {
      readouts.map(|readout| world.get::<Label>(readout).unwrap().text.clone())
    };

    assert_eq!(text(&world), ["FOO 00000", "BAR 00"]);

    world.insert_resource(status);
    world.run_system_once(Readout::sync).unwrap();

    assert_eq!(text(&world), ["FOO 00042", "BAR 00"]);
  }
}
