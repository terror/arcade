use super::*;

pub(crate) struct Hud;

impl Hud {
  pub(crate) fn sync(
    climb: Res<Climb>,
    flier: Single<&Flier>,
    mut status: ResMut<Status>,
  ) {
    for (key, value) in [
      ("flights", climb.flights.to_string()),
      ("height", climb.height.to_string()),
      ("held", (flier.grip == Grip::Held).to_string()),
      ("hops", climb.hops.to_string()),
      ("latched", flier.latch.is_some().to_string()),
      ("score", climb.score().to_string()),
    ] {
      if status.get(key) != Some(value.as_str()) {
        status.set(key, value);
      }
    }
  }
}

#[cfg(test)]
mod tests {
  use {super::*, bevy::ecs::system::RunSystemOnce};

  #[test]
  fn sync() {
    let mut world = World::new();

    world.insert_resource(Climb {
      bonus: 25,
      carry: 0.5,
      flights: 2,
      height: 40,
      hops: 1,
    });

    world.init_resource::<Status>();

    world.spawn(Flier::default());

    world.run_system_once(Hud::sync).unwrap();

    let status = world.resource::<Status>();

    assert_eq!(
      ["flights", "height", "held", "hops", "latched", "score"]
        .map(|key| status.get(key)),
      [
        Some("2"),
        Some("40"),
        Some("false"),
        Some("1"),
        Some("false"),
        Some("65")
      ],
    );
  }
}
