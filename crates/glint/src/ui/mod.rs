//! The view: the shell (title bar, dock, toasts), the pages and the widgets they share.

pub mod blobs;
pub mod design;
mod details;
mod dock;
mod icons;
pub mod kit;
mod lightbox;
mod login;
mod menu;
pub mod mini;
pub mod np;

mod outline;
pub(crate) mod pages;

pub use pages::take_hscroll_dirty;
pub mod settings;
mod shapes;
mod shell;
pub mod splash;

pub use pages::wave_title;
pub use shell::view;
