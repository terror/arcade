use {
  self::{control::Control, entry::Entry, error::Error, step::Step},
  engine::{Game, Ink},
  serde::Serialize,
  snafu::{ErrorCompat, ResultExt, Snafu},
  std::{
    fmt::Write,
    fs::{self, File},
    io::{self, BufWriter},
    path::{Path, PathBuf},
    process,
  },
};

mod control;
mod entry;
mod error;
mod step;

type Result<T = (), E = Error> = std::result::Result<T, E>;

fn catalog(games: &[Game]) -> Result<String> {
  let entries = games.iter().map(Entry::from).collect::<Vec<Entry>>();

  let mut catalog =
    serde_json::to_string_pretty(&entries).context(error::Serialize)?;

  catalog.push('\n');

  Ok(catalog)
}

fn cover(game: &Game, path: &Path) -> Result {
  let bitmap = (game.cover)().context(error::Cover { slug: game.slug })?;

  let mut encoder = png::Encoder::new(
    BufWriter::new(File::create(path).context(error::Io { path })?),
    bitmap.width().into(),
    bitmap.height().into(),
  );

  encoder.set_color(png::ColorType::Rgba);

  encoder
    .write_header()
    .and_then(|mut writer| writer.write_image_data(&bitmap.rgba()))
    .context(error::Encode { path })
}

fn generate(games: &[Game], root: &Path) -> Result {
  let covers = root.join("public/covers");
  let generated = root.join("src/generated");

  for directory in [&covers, &generated] {
    fs::create_dir_all(directory).context(error::Io { path: directory })?;
  }

  for game in games {
    cover(game, &covers.join(format!("{}.png", game.slug)))?;
  }

  write(&generated.join("catalog.json"), &catalog(games)?)?;
  write(&generated.join("palette.css"), &palette())?;

  Ok(())
}

fn main() {
  let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../www");

  if let Err(error) = generate(arcade::GAMES, &root) {
    eprintln!("error: {error}");

    for cause in error.iter_chain().skip(1) {
      eprintln!("because: {cause}");
    }

    process::exit(1);
  }
}

fn palette() -> String {
  let mut palette = String::from(":root {\n");

  for ink in Ink::ALL {
    let [red, green, blue] = ink.rgb();
    writeln!(palette, "  --ink-{ink}: #{red:02x}{green:02x}{blue:02x};")
      .unwrap();
  }

  palette.push_str("}\n");

  palette
}

fn write(path: &Path, contents: &str) -> Result {
  fs::write(path, contents).context(error::Io { path })
}

#[cfg(test)]
mod tests {
  use {
    super::*,
    engine::{Bitmap, Cue, Goal, Lesson},
    indoc::indoc,
    std::io::BufReader,
  };

  const GAME: Game = Game {
    controls: &[("foo", "bar")],
    cover: || Bitmap::parse("05"),
    description: "baz",
    lessons: &[Lesson {
      cue: Cue::Tap,
      goal: Goal::Above("foo", 1),
      spot: "",
      text: "bar",
    }],
    name: "Bob",
    plugin: |_| {},
    slug: "bob",
  };

  #[test]
  fn cover_failure() {
    let game = Game {
      cover: || Bitmap::parse(""),
      ..GAME
    };

    let directory = tempfile::tempdir().unwrap();

    let error = generate(&[game], directory.path()).unwrap_err();

    assert_eq!(
      error
        .iter_chain()
        .map(ToString::to_string)
        .collect::<Vec<String>>(),
      ["failed to draw cover for `bob`", "bitmap is empty"],
    );
  }

  #[test]
  fn generates_site_assets() {
    let directory = tempfile::tempdir().unwrap();

    generate(&[GAME], directory.path()).unwrap();

    assert_eq!(
      fs::read_to_string(directory.path().join("src/generated/catalog.json"))
        .unwrap(),
      indoc! {r#"
        [
          {
            "controls": [
              {
                "action": "bar",
                "input": "foo"
              }
            ],
            "cover": "/covers/bob.png",
            "description": "baz",
            "lessons": [
              {
                "goal": "foo",
                "text": "bar"
              }
            ],
            "name": "Bob",
            "slug": "bob"
          }
        ]
      "#},
    );

    assert_eq!(
      fs::read_to_string(directory.path().join("src/generated/palette.css"))
        .unwrap(),
      indoc! {"
        :root {
          --ink-void: #0d0b1a;
          --ink-night: #1c1a3a;
          --ink-dusk: #33305f;
          --ink-slate: #5a5a8c;
          --ink-mist: #9a9ac4;
          --ink-bone: #f2efe2;
          --ink-cherry: #ff4d6d;
          --ink-ember: #ff8a3d;
          --ink-gold: #ffd23f;
          --ink-lime: #9be564;
          --ink-jade: #2fbf71;
          --ink-aqua: #3ddbd9;
          --ink-azure: #3a86ff;
          --ink-violet: #8f5bff;
          --ink-orchid: #ff6ac1;
          --ink-wine: #8c2f5f;
        }
      "},
    );

    let mut reader = png::Decoder::new(BufReader::new(
      File::open(directory.path().join("public/covers/bob.png")).unwrap(),
    ))
    .read_info()
    .unwrap();

    let mut pixels = vec![0; reader.output_buffer_size().unwrap()];

    let info = reader.next_frame(&mut pixels).unwrap();

    assert_eq!(
      (info.width, info.height, pixels),
      (2, 1, vec![0x0d, 0x0b, 0x1a, 0xff, 0xf2, 0xef, 0xe2, 0xff]),
    );
  }
}
