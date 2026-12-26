use bevy::window::WindowMode;
use bevy_egui::EguiPlugin;
use bevy_framepace::Limiter;
use bevy_inspector_egui::quick::WorldInspectorPlugin;

#[cfg(feature = "avian")]
use crate::aseprite::collider::AsepriteColliderPlugin;
use crate::{
    aseprite::{
        AsepriteExtPlugin, animation::AsepriteAnimationPlugin, hitbox::AsepriteHitboxPlugin,
    },
    ldtk::int_grid_cells::IntGridCellsPlugin,
    movement::MovementPlugin,
    prelude::*,
    ui::UiPlugin,
};

pub struct Default2DGameSettings {
    pub game_res: GameResSettings,
    // TODO: should be gated behind a feature
    pub use_ldtk: bool,
    pub use_egui_inspector: bool,
}
impl Default2DGameSettings {
    fn with_egui_inspector(mut self) -> Self {
        self.use_egui_inspector = true;
        self
    }
}
impl Default for Default2DGameSettings {
    fn default() -> Self {
        Self {
            game_res: Default::default(),
            use_ldtk: true,
            use_egui_inspector: false,
        }
    }
}

pub struct GameResSettings {
    /// How large (in pixels) the game viewport is
    pub resolution: UVec2,
    pub window_scale: u32,
    pub camera_texel_res: u32,
    pub window_mode: WindowMode,
}
impl Default for GameResSettings {
    fn default() -> Self {
        Self::new(NES, 2)
    }
}
impl GameResSettings {
    /// New game res with `Windowed` mode
    pub fn new(resolution: UVec2, window_scale: u32) -> Self {
        Self {
            resolution,
            window_scale,
            camera_texel_res: 1,
            window_mode: WindowMode::Windowed,
        }
    }

    pub fn with_cam_texel_res(mut self, res: u32) -> Self {
        self.camera_texel_res = res;
        self
    }

    /// New game res with borderless fullscreen mode
    pub fn new_fullscreen(resolution: UVec2, window_scale: u32) -> Self {
        Self {
            resolution,
            window_scale,
            camera_texel_res: 1,
            window_mode: WindowMode::BorderlessFullscreen(MonitorSelection::Current),
        }
    }
}

pub trait AppExt {
    fn setup_for_default_2d_pixel_game(self, settings: Default2DGameSettings) -> Self;
}

impl AppExt for App {
    /// Will add the PixelPerfectCameraPlugin and set up DefaultPlugins
    ///
    /// Sets up `bevy_framepace` to cap the FPS at 60
    fn setup_for_default_2d_pixel_game(mut self, settings: Default2DGameSettings) -> Self {
        // Dev builds stay unfocused so cargo-watch reloads don't steal editor focus (macOS).
        let window_plugin = WindowPlugin::default()
            .at_position(IVec2::new(2, 2))
            .with_resolution_of(settings.game_res.resolution, settings.game_res.window_scale)
            .with_present_mode(bevy::window::PresentMode::Immediate)
            .with_window_mode(settings.game_res.window_mode)
            .with_focused(!cfg!(debug_assertions));

        self.add_plugins(
            DefaultPlugins
                .set(window_plugin)
                .set(ImagePlugin::default_nearest())
                // Gilrs listens to all HID devices on macOS; keyboard input (WASD) triggers
                // spurious "Failed to find device" warnings when no gamepad is connected.
                .disable::<GilrsPlugin>(),
        )
        .add_plugins(DebugHitboxPlugin)
        .add_plugins(AsepriteAnimationPlugin)
        .add_plugins(AsepriteExtPlugin)
        .add_plugins(
            PixelPerfectCameraPlugin::of_size(settings.game_res.resolution)
                .with_res(settings.game_res.camera_texel_res),
        )
        .add_plugins(AsepriteHitboxPlugin)
        .add_plugins(MovementPlugin)
        .add_plugins(UiPlugin)
        .add_plugins(bevy_framepace::FramepacePlugin)
        .add_plugins(EguiPlugin::default())
        .add_plugins(AsepriteUltraPlugin)
        .add_systems(Startup, set_fps);

        #[cfg(feature = "avian")]
        self.add_plugins(AsepriteColliderPlugin);

        if settings.use_ldtk {
            self.add_plugins(LdtkPlugin).add_plugins(IntGridCellsPlugin);
        }
        if settings.use_egui_inspector {
            self.add_plugins(WorldInspectorPlugin::new());
        }

        self
    }
}

fn set_fps(mut settings: ResMut<bevy_framepace::FramepaceSettings>) {
    settings.limiter = Limiter::from_framerate(60.)
}
