use super::*;

pub struct Engine(pub Game);

impl Plugin for Engine {
  fn build(&self, app: &mut App) {
    app
      .add_plugins(DefaultPlugins.set(ImagePlugin::default_nearest()).set(
        WindowPlugin {
          primary_window: Some(Window {
            canvas: Some(Screen::CANVAS.into()),
            fit_canvas_to_parent: true,
            resolution: WindowResolution::new(
              u32::from(Screen::WIDTH) * 3,
              u32::from(Screen::HEIGHT) * 3,
            ),
            title: self.0.name.into(),
            ..default()
          }),
          ..default()
        },
      ))
      .insert_resource(ClearColor(Ink::Void.into()))
      .insert_resource(Time::<Fixed>::from_hz(120.0))
      .insert_resource(self.0)
      .insert_resource(Rng::new(1))
      .insert_resource(Save::open(self.0.slug))
      .insert_resource(Speaker::open())
      .init_resource::<Coach>()
      .init_resource::<Controls>()
      .init_resource::<Outcome>()
      .init_resource::<Shake>()
      .init_resource::<Status>()
      .init_state::<Phase>()
      .add_systems(Startup, (Screen::setup, Overlay::setup))
      .add_systems(
        PreUpdate,
        (
          Controls::read,
          Controls::repeat,
          (Coach::seek, Coach::guide, Coach::rescue)
            .chain()
            .run_if(in_state(Phase::Playing)),
        )
          .chain()
          .after(InputSystems),
      )
      .add_systems(
        Update,
        (
          Animation::tick,
          Blink::tick,
          Canvas::paint,
          (Coach::draw, Coach::report).run_if(
            resource_changed::<Coach>.or_eager(resource_changed::<Save>),
          ),
          Coach::point,
          Coach::press,
          (
            Readout::sync.run_if(resource_changed::<Status>),
            Label::render,
          )
            .chain(),
          Lifetime::expire,
          Overlay::paused,
          Phase::advance.run_if(not(in_state(Phase::Playing))),
          Phase::pause.run_if(in_state(Phase::Playing)),
          Phase::report.run_if(state_changed::<Phase>),
          Save::report.run_if(resource_changed::<Save>),
          Shake::rumble,
          Shake::tremble,
          Speaker::report.run_if(resource_changed::<Speaker>),
          Speaker::toggle,
        ),
      )
      .add_systems(
        FixedUpdate,
        (Body::step, Glide::step)
          .in_set(Motion)
          .run_if(in_state(Phase::Playing)),
      )
      .add_systems(
        OnEnter(Phase::Over),
        (Save::record, Overlay::over, Speaker::over).chain(),
      )
      .add_systems(OnEnter(Phase::Playing), (Coach::open, Speaker::start))
      .add_systems(OnExit(Phase::Playing), Coach::close)
      .add_systems(PostUpdate, Speaker::play)
      .add_systems(OnEnter(Phase::Title), Overlay::title);

    #[cfg(target_arch = "wasm32")]
    app.add_systems(
      PostUpdate,
      (
        Save::flush.run_if(resource_changed::<Save>),
        Speaker::flush.run_if(resource_changed::<Speaker>),
        Status::publish.run_if(resource_changed::<Status>),
      ),
    );

    (self.0.plugin)(app);
  }
}
