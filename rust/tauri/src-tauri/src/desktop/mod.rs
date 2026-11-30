mod shell;
mod tray;
mod window;

pub use shell::{open_config_folder, open_folder};
pub use tray::setup_tray;
pub use window::{hide_main, show_main, toggle_main};
