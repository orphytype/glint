//! Main page router: Home, Search, Library, and Album/Playlist/Artist detail views.

mod detail;
mod downloads;
mod garden;
pub(crate) use garden::mobile_source_pill;
pub(crate) use library::track_matches_filter;
pub use shared::{clear_scroll_caches, take_hscroll_dirty};
mod home;
mod library;
mod search;
mod shared;

use rune::El;

use crate::app::{Page, State};

pub use garden::bug_spots;
pub use shared::wave_title;

pub fn page(s: &State, w: f32, h: f32) -> El {
    match &s.page {
        Page::Home => home::home(s, w, h),
        Page::Explore => home::explore(s, w),
        Page::Search => search::search(s, w),
        Page::Library => library::library(s, w),
        Page::Downloads => downloads::downloads(s, w),
        Page::Album(_) | Page::Playlist(..) | Page::Artist(_) => detail::detail(s, w),
    }
}
