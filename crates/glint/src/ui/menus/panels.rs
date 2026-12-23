use crate::app::State;
use crate::i18n::S;
use crate::store::{LyricLook, StageLook};

pub fn lyric_rows() -> [(S, [S; 3]); 2] {
    [(S::LyricSize, [S::SizeSmall, S::SizeMedium, S::SizeLarge]), (S::LyricAlign, [S::AlignLeft, S::AlignCenter, S::AlignRight])]
}

pub fn stage_value(s: &State, i: usize) -> u8 {
    let ly = &s.settings.lyric_look;
    [ly.size, ly.align][i.min(1)]
}

pub fn set_stage_value(s: &mut State, i: usize, v: u8) {
    let ly = &mut s.settings.lyric_look;
    match i {
        0 => ly.size = v,
        _ => ly.align = v,
    }
    s.mark_settings_dirty();
}

pub fn look_changed(s: &State) -> bool {
    s.settings.stage != StageLook::default() || s.settings.lyric_look != LyricLook::default()
}

pub fn reset_look(s: &mut State) {
    s.settings.stage = StageLook::default();
    s.settings.lyric_look = LyricLook::default();
    s.mark_settings_dirty();
}
