#[cfg(target_os = "linux")]
mod kde;
mod preferences;
#[cfg(not(target_arch = "wasm32"))]
pub mod wallpaper;

pub use nori_ui::{Caption as Command, WindowButtons};
pub use nori_winit::{Outcome, WindowHost};
pub use preferences::Preferences;

use nori_winit::{ResizeBorder, WindowBuilder};
use shrimply_editing_api::protocol::BuildVersion;
use winit::{error::OsError, event_loop::ActiveEventLoop};

pub fn create(event_loop: &ActiveEventLoop, editor: bool) -> Result<WindowHost, OsError> {
    let (initial, minimum) = if editor {
        ([1800, 1100], [360, 440])
    } else {
        ([760, 560], [440, 350])
    };
    let title = if is_krimply() {
        "Krimply"
    } else if BuildVersion::release_channel() == Some("dev") {
        "Shrimply Dev"
    } else {
        "Shrimply"
    };
    let builder = builder(title);
    #[cfg(target_arch = "wasm32")]
    let builder = builder.canvas(crate::canvas());
    builder
        .size(initial)
        .minimum_size(minimum)
        .build(event_loop)
}

pub fn builder(title: &str) -> WindowBuilder {
    let (application_id, process_name) = if is_krimply() {
        ("io.github.basdoas.Krimply", "krimply")
    } else if cfg!(debug_assertions) {
        ("dev.shrimply.Shrimply.Devel", "shrimply")
    } else if BuildVersion::release_channel() == Some("dev") {
        ("dev.shrimply.Shrimply.Dev", "shrimply")
    } else {
        ("dev.shrimply.Shrimply", "shrimply")
    };
    WindowBuilder::new(title)
        .application_id(application_id, process_name)
        .client_decorations(ResizeBorder::new(12.0).corner_extent(24.0))
        .transparent(cfg!(any(target_os = "linux", target_os = "macos", windows)))
}

fn is_krimply() -> bool {
    std::env::var("SHRIMPLY_APPLICATION_ID").is_ok_and(|id| id == "io.github.basdoas.Krimply")
}
