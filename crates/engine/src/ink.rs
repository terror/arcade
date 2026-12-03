use super::*;

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum Ink {
  Aqua,
  Azure,
  Bone,
  Cherry,
  Dusk,
  Ember,
  Gold,
  Jade,
  Lime,
  Mist,
  Night,
  Orchid,
  Slate,
  Violet,
  Void,
  Wine,
}

impl Ink {
  pub const ALL: [Self; 16] = [
    Self::Void,
    Self::Night,
    Self::Dusk,
    Self::Slate,
    Self::Mist,
    Self::Bone,
    Self::Cherry,
    Self::Ember,
    Self::Gold,
    Self::Lime,
    Self::Jade,
    Self::Aqua,
    Self::Azure,
    Self::Violet,
    Self::Orchid,
    Self::Wine,
  ];

  pub(crate) fn from_symbol(symbol: char) -> Option<Self> {
    let index = usize::try_from(symbol.to_digit(16)?).ok()?;
    Self::ALL.get(index).copied()
  }

  #[must_use]
  pub fn rgb(self) -> [u8; 3] {
    match self {
      Self::Aqua => [0x3d, 0xdb, 0xd9],
      Self::Azure => [0x3a, 0x86, 0xff],
      Self::Bone => [0xf2, 0xef, 0xe2],
      Self::Cherry => [0xff, 0x4d, 0x6d],
      Self::Dusk => [0x33, 0x30, 0x5f],
      Self::Ember => [0xff, 0x8a, 0x3d],
      Self::Gold => [0xff, 0xd2, 0x3f],
      Self::Jade => [0x2f, 0xbf, 0x71],
      Self::Lime => [0x9b, 0xe5, 0x64],
      Self::Mist => [0x9a, 0x9a, 0xc4],
      Self::Night => [0x1c, 0x1a, 0x3a],
      Self::Orchid => [0xff, 0x6a, 0xc1],
      Self::Slate => [0x5a, 0x5a, 0x8c],
      Self::Violet => [0x8f, 0x5b, 0xff],
      Self::Void => [0x0d, 0x0b, 0x1a],
      Self::Wine => [0x8c, 0x2f, 0x5f],
    }
  }

  #[must_use]
  pub fn shades(self) -> (Self, Self) {
    match self {
      Self::Aqua => (Self::Bone, Self::Azure),
      Self::Azure => (Self::Aqua, Self::Violet),
      Self::Bone => (Self::Bone, Self::Mist),
      Self::Cherry => (Self::Orchid, Self::Wine),
      Self::Dusk => (Self::Slate, Self::Night),
      Self::Ember => (Self::Gold, Self::Cherry),
      Self::Gold => (Self::Bone, Self::Ember),
      Self::Jade => (Self::Lime, Self::Dusk),
      Self::Lime => (Self::Bone, Self::Jade),
      Self::Mist => (Self::Bone, Self::Slate),
      Self::Night => (Self::Dusk, Self::Void),
      Self::Orchid => (Self::Bone, Self::Violet),
      Self::Slate => (Self::Mist, Self::Dusk),
      Self::Violet => (Self::Orchid, Self::Dusk),
      Self::Void => (Self::Night, Self::Void),
      Self::Wine => (Self::Cherry, Self::Night),
    }
  }
}

impl Display for Ink {
  fn fmt(&self, f: &mut Formatter) -> fmt::Result {
    write!(f, "{}", format!("{self:?}").to_lowercase())
  }
}

impl From<Ink> for Color {
  fn from(ink: Ink) -> Self {
    let [red, green, blue] = ink.rgb();
    Self::srgb_u8(red, green, blue)
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn display() {
    assert_eq!(Ink::Void.to_string(), "void");
  }

  #[test]
  fn from_symbol() {
    #[track_caller]
    fn case(symbol: char, expected: Option<Ink>) {
      assert_eq!(Ink::from_symbol(symbol), expected);
    }

    case('0', Some(Ink::Void));
    case('5', Some(Ink::Bone));
    case('f', Some(Ink::Wine));
    case('g', None);
  }
}
