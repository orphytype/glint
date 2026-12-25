pub use glint_core::diagnostics::{clear, event, init, is_enabled, log_memory, read_full_export, read_tail, set_enabled, total_bytes, trim_working_set, trim_working_set_if_above};

use crate::store::Settings;

pub fn write_system(settings: &Settings, method: glint_update::Method, win_size: [f32; 2]) {
    let gpu = rune::marks::notes().into_iter().find(|(k, _)| *k == "adapter").map_or("pending", |(_, v)| v);
    glint_core::diagnostics::write_system(settings, &format!("{method:?}"), win_size, gpu);
}
