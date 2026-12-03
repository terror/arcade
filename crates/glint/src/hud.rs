use super::*;

pub(crate) struct Hud;

impl Hud {
  pub(crate) fn sync(
    cursor: Res<Cursor>,
    mirrors: Res<Mirrors>,
    tally: Res<Tally>,
    mut status: ResMut<Status>,
  ) {
    status.set("beam", mirrors.beam().cells.len());
    status.set("bloomed", tally.bloomed);
    status.set("cursor", format!("{},{}", cursor.0.x, cursor.0.y));
    status.set("lit", tally.lit);
    status.set("score", tally.score);
    status.set("wilted", tally.wilted);
  }
}

#[cfg(test)]
mod tests {
  use {super::*, bevy::ecs::system::RunSystemOnce};

  #[test]
  fn sync() {
    let mut world = World::new();

    world.insert_resource(Tally {
      bloomed: 4,
      lit: 2,
      score: 50,
      wilted: 1,
    });

    world.init_resource::<Cursor>();
    world.init_resource::<Mirrors>();
    world.init_resource::<Status>();

    world.run_system_once(Hud::sync).unwrap();

    let status = world.resource::<Status>();

    assert_eq!(
      ["beam", "bloomed", "cursor", "lit", "score", "wilted"]
        .map(|key| status.get(key)),
      [
        Some("19"),
        Some("4"),
        Some("0,4"),
        Some("2"),
        Some("50"),
        Some("1"),
      ],
    );
  }
}
