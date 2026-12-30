pub mod blobs;
pub mod components;
pub mod design;
pub mod design_board;
mod details;
mod dock;
mod icons;
pub use components as kit;
mod lightbox;
mod login;
mod menus;
use menus as menu;
pub mod mini_player;
pub use mini_player as mini;
pub mod now_playing;
pub use now_playing as np;

mod outline;
pub(crate) mod pages;

pub use pages::take_hscroll_dirty;
pub mod settings;
mod shapes;
mod shell;
pub mod splash;

pub use pages::wave_title;
pub use shell::view;
