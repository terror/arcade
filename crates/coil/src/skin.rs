use super::*;

#[derive(Default, Resource)]
pub(crate) struct Skin {
  pub(crate) berry: Handle<Image>,
  pub(crate) body: Handle<Image>,
  pub(crate) head: Handle<Image>,
}

impl Skin {
  pub(crate) fn berry() -> Result<Bitmap> {
    Bitmap::parse(
      "
      ...9..
      ..9...
      .6666.
      665666
      66666f
      .66ff.
      ",
    )
  }

  pub(crate) fn body() -> Bitmap {
    Art::brick(8, 8, Ink::Jade)
  }

  pub(crate) fn head() -> Result<Bitmap> {
    Bitmap::parse(
      "
      .999999.
      90999909
      90999909
      99999999
      99999999
      99999999
      99999999
      .999999.
      ",
    )
  }

  pub(crate) fn new(images: &mut Assets<Image>) -> Result<Self> {
    Ok(Self {
      berry: images.add(Self::berry()?.image()),
      body: images.add(Self::body().image()),
      head: images.add(Self::head()?.image()),
    })
  }
}
