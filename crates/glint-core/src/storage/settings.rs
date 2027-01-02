use serde::{Deserialize, Serialize};

pub const ACCENT_COUNT: usize = 6;
pub const SEARCH_HISTORY: usize = 12;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum ThemeMode {
    #[default]
    Dark,
    Light,
    System,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum Repeat {
    #[default]
    Off,
    All,
    One,
}

impl Repeat {
    pub fn next(self) -> Repeat {
        match self {
            Repeat::Off => Repeat::All,
            Repeat::All => Repeat::One,
            Repeat::One => Repeat::Off,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum QualityPref {
    Saver,
    #[default]
    Balanced,
    #[serde(alias = "Lossless")]
    Best,
}

impl QualityPref {
    pub fn api(self) -> crate::api::Quality {
        match self {
            QualityPref::Saver => crate::api::Quality::Saver,
            QualityPref::Balanced => crate::api::Quality::Balanced,
            QualityPref::Best => crate::api::Quality::Best,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum PlayerLayout {
    #[serde(alias = "Auto", alias = "Comfortable", alias = "Card", alias = "Classic")]
    Standard,
    #[default]
    #[serde(alias = "Cover", alias = "Compact")]
    Focus,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum MiniStyle {
    Compact,
    #[default]
    Standard,
    Cover,
}

impl MiniStyle {
    pub fn size(self) -> (f32, f32) {
        match self {
            MiniStyle::Compact => (416.0, 72.0),
            MiniStyle::Standard => (388.0, 158.0),
            MiniStyle::Cover => (268.0, 326.0),
        }
    }

    pub fn next(self) -> MiniStyle {
        match self {
            MiniStyle::Compact => MiniStyle::Standard,
            MiniStyle::Standard => MiniStyle::Cover,
            MiniStyle::Cover => MiniStyle::Compact,
        }
    }
}

const STAGE_V: u8 = 7;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct StageLook {
    #[serde(default)]
    pub card: bool,
    #[serde(default)]
    pub v: u8,
}

impl Default for StageLook {
    fn default() -> Self {
        StageLook { card: false, v: STAGE_V }
    }
}

impl StageLook {
    pub fn sanitized(self) -> StageLook {
        if self.v < 2 {
            return StageLook::default();
        }
        StageLook { card: self.card, v: STAGE_V }
    }
}

const LYRIC_FONTS: u8 = 2;

const LYRIC_V: u8 = 3;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct LyricLook {
    pub size: u8,
    #[serde(default)]
    pub align: u8,
    #[serde(rename = "face")]
    pub font: u8,
    #[serde(default)]
    pub v: u8,
}

impl Default for LyricLook {
    fn default() -> Self {
        LyricLook { size: 2, align: 1, font: 0, v: LYRIC_V }
    }
}

impl LyricLook {
    pub fn sanitized(self) -> LyricLook {
        if self.v < 2 && (self.size, self.align, self.font) == (1, 0, 1) {
            return LyricLook::default();
        }
        let size = if self.v == 0 { [1, 1, 2][usize::from(self.size.min(2))] } else { self.size.min(2) };
        let font = if self.v < LYRIC_V { u8::from(self.font >= 2) } else { self.font.min(LYRIC_FONTS - 1) };
        LyricLook { size, align: self.align.min(2), font, v: LYRIC_V }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum UiScale {
    S80,
    S90,
    #[default]
    S100,
    S110,
    S125,
}

impl UiScale {
    pub const ALL: [UiScale; 5] = [UiScale::S80, UiScale::S90, UiScale::S100, UiScale::S110, UiScale::S125];
    pub const LABELS: [&'static str; 5] = ["80%", "90%", "100%", "110%", "125%"];

    pub fn factor(self) -> f32 {
        match self {
            UiScale::S80 => 0.80,
            UiScale::S90 => 0.90,
            UiScale::S100 => 1.0,
            UiScale::S110 => 1.10,
            UiScale::S125 => 1.25,
        }
    }

    pub fn step(self, dir: i8) -> UiScale {
        let idx = Self::ALL.iter().position(|&s| s == self).unwrap_or(2) as i8;
        Self::ALL[(idx + dir).clamp(0, (Self::ALL.len() - 1) as i8) as usize]
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum FpsCap {
    #[default]
    Refresh,
    Fps120,
    Fps60,
}

impl FpsCap {
    pub fn step_us(self) -> u32 {
        match self {
            FpsCap::Refresh => 0,
            FpsCap::Fps120 => 8_333,
            FpsCap::Fps60 => 16_667,
        }
    }

    pub fn hz(self) -> f32 {
        match self {
            FpsCap::Refresh => 0.0,
            FpsCap::Fps120 => 120.0,
            FpsCap::Fps60 => 60.0,
        }
    }

    pub fn max_hz(self) -> Option<u32> {
        match self {
            FpsCap::Refresh => None,
            FpsCap::Fps120 => Some(120),
            FpsCap::Fps60 => Some(60),
        }
    }

    pub fn code(self) -> u8 {
        match self {
            FpsCap::Refresh => 0,
            FpsCap::Fps120 => 1,
            FpsCap::Fps60 => 2,
        }
    }

    pub fn from_code(code: u8) -> FpsCap {
        match code {
            1 => FpsCap::Fps120,
            2 => FpsCap::Fps60,
            _ => FpsCap::Refresh,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum ShaderFps {
    Fps30,
    #[default]
    #[serde(alias = "Fps120", alias = "Refresh")]
    Fps60,
}

impl ShaderFps {
    pub fn step_us(self) -> u32 {
        match self {
            ShaderFps::Fps60 => 16_667,
            ShaderFps::Fps30 => 33_333,
        }
    }

    pub fn hz(self) -> f32 {
        match self {
            ShaderFps::Fps60 => 60.0,
            ShaderFps::Fps30 => 30.0,
        }
    }

    pub fn code(self) -> u8 {
        match self {
            ShaderFps::Fps60 => 2,
            ShaderFps::Fps30 => 3,
        }
    }

    pub fn from_code(code: u8) -> ShaderFps {
        match code {
            3 => ShaderFps::Fps30,
            _ => ShaderFps::Fps60,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ShaderQuality {
    Low,
    Medium,
    High,
}

impl Default for ShaderQuality {
    fn default() -> Self {
        if cfg!(target_os = "android") { ShaderQuality::Medium } else { ShaderQuality::High }
    }
}

impl ShaderQuality {
    pub fn blur_div(self, _has_veil: bool, min_glass_sigma: f32) -> u32 {
        match self {
            ShaderQuality::Low => 8,
            ShaderQuality::Medium => 4,
            ShaderQuality::High => {
                if min_glass_sigma >= 12.0 {
                    4
                } else {
                    2
                }
            }
        }
    }

    pub fn veil_div(self) -> u32 {
        match self {
            ShaderQuality::Low => 8,
            ShaderQuality::Medium | ShaderQuality::High => 4,
        }
    }

    pub fn max_pyr_hz(self) -> f64 {
        match self {
            ShaderQuality::Low => 20.0,
            ShaderQuality::Medium => 30.0,
            ShaderQuality::High => 120.0,
        }
    }

    pub fn code(self) -> u8 {
        match self {
            ShaderQuality::Low => 0,
            ShaderQuality::Medium => 1,
            ShaderQuality::High => 2,
        }
    }

    pub fn from_code(code: u8) -> ShaderQuality {
        match code {
            0 => ShaderQuality::Low,
            1 => ShaderQuality::Medium,
            _ => ShaderQuality::High,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum VolumeStyle {
    #[default]
    VerticalHover,
    Inline,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum UiSoundTheme {
    #[default]
    Paper,
    Glass,
    Soft,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum UiSoundLevel {
    Subtle,
    #[default]
    Normal,
    Strong,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub lang: Option<String>,
    pub accent: usize,
    pub theme: ThemeMode,
    pub ui_scale: UiScale,
    pub reduce_motion: bool,
    pub fps_cap: FpsCap,
    pub shader_fps: ShaderFps,
    pub shader_quality: ShaderQuality,
    pub volume_style: VolumeStyle,
    pub dock_seek_always: bool,
    pub quality: QualityPref,
    pub player_layout: PlayerLayout,
    pub volume: f32,
    pub shuffle: bool,
    pub repeat: Repeat,
    pub eq_enabled: bool,
    pub eq_preamp: f32,
    pub eq_gains: [f32; 10],
    pub wave: String,
    pub wave_tunes: std::collections::BTreeMap<String, WaveTune>,
    pub wave_look: WaveLook,
    pub home_look: HomePlayerLook,
    pub show_tray: bool,
    pub auto_update: bool,
    pub logging: bool,
    pub show_fps: bool,
    pub close_to_tray: bool,
    pub autostart: bool,
    pub autostart_hidden: bool,
    pub fkcensor: bool,
    pub less_ai: bool,
    pub seasonal_icon: bool,
    pub play_on_launch: bool,
    pub search_history: Vec<String>,
    pub stage: StageLook,
    pub lyric_look: LyricLook,
    pub pinned: Vec<PinnedSetting>,
    pub keys: std::collections::BTreeMap<String, String>,
    pub mini_style: MiniStyle,
    pub mini_always_on_top: bool,
    pub mini_opacity: f32,
    pub mini_on_close: bool,
    pub mini_pos: Option<(i32, i32)>,
    pub normalize_volume: bool,
    pub crossfade_secs: u8,
    pub output_device: Option<String>,
    pub custom_cache_dir: Option<String>,
    pub offline_mode: bool,
    pub discord_rpc: bool,
    pub winter_fx: bool,
    pub winter_fx_season: u16,
    pub snow_style: SnowStyle,
    pub snow_density: SnowDensity,
    pub new_year_greeted: u16,
    pub new_year_upcoming_greeted: u16,
    pub ui_sounds: bool,
    pub ui_sound_theme: UiSoundTheme,
    pub ui_sound_level: UiSoundLevel,
    pub ui_sound_typing: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct PinnedSetting {
    pub kind: String,
    pub id: String,
    pub secondary: i64,
    pub title: String,
    pub cover: Option<String>,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            lang: None,
            accent: 0,
            theme: ThemeMode::Dark,
            ui_scale: UiScale::S100,
            reduce_motion: false,
            fps_cap: FpsCap::Refresh,
            shader_fps: ShaderFps::default(),
            shader_quality: ShaderQuality::default(),
            volume_style: VolumeStyle::VerticalHover,
            dock_seek_always: true,
            quality: QualityPref::Balanced,
            player_layout: PlayerLayout::Focus,
            volume: 0.8,
            shuffle: false,
            repeat: Repeat::Off,
            eq_enabled: false,
            eq_preamp: 0.0,
            eq_gains: [0.0; 10],
            wave: "onyourwave".into(),
            wave_tunes: std::collections::BTreeMap::new(),
            wave_look: WaveLook::default(),
            home_look: HomePlayerLook::default(),
            show_tray: true,
            auto_update: true,
            logging: true,
            show_fps: false,
            close_to_tray: false,
            autostart: false,
            autostart_hidden: true,
            fkcensor: true,
            less_ai: false,
            seasonal_icon: true,
            play_on_launch: false,
            search_history: Vec::new(),
            stage: StageLook::default(),
            lyric_look: LyricLook::default(),
            pinned: Vec::new(),
            keys: std::collections::BTreeMap::new(),
            mini_style: MiniStyle::Standard,
            mini_always_on_top: true,
            mini_opacity: 0.95,
            mini_on_close: false,
            mini_pos: None,
            normalize_volume: false,
            crossfade_secs: 0,
            output_device: None,
            custom_cache_dir: None,
            offline_mode: false,
            discord_rpc: true,
            winter_fx: true,
            winter_fx_season: 0,
            snow_style: SnowStyle::Mixed,
            snow_density: SnowDensity::Normal,
            new_year_greeted: 0,
            new_year_upcoming_greeted: 0,
            ui_sounds: true,
            ui_sound_theme: UiSoundTheme::Paper,
            ui_sound_level: UiSoundLevel::Normal,
            ui_sound_typing: true,
        }
    }
}

impl Settings {
    pub fn sanitized(mut self) -> Settings {
        self.accent = self.accent.min(ACCENT_COUNT - 1);
        self.crossfade_secs = self.crossfade_secs.min(12);
        if self.output_device.as_deref().is_some_and(|d| d.trim().is_empty()) {
            self.output_device = None;
        }
        if self.custom_cache_dir.as_deref().is_some_and(|d| d.trim().is_empty()) {
            self.custom_cache_dir = None;
        }
        self.volume = if self.volume.is_finite() { self.volume.clamp(0.0, 1.0) } else { 0.8 };
        self.mini_opacity = if self.mini_opacity.is_finite() { self.mini_opacity.clamp(0.65, 1.0) } else { 0.95 };
        self.eq_preamp = if self.eq_preamp.is_finite() { self.eq_preamp.clamp(-12.0, 12.0) } else { 0.0 };
        for g in &mut self.eq_gains {
            *g = if g.is_finite() { g.clamp(-12.0, 12.0) } else { 0.0 };
        }
        self.search_history.retain(|q| !q.trim().is_empty());
        for q in &mut self.search_history {
            *q = q.trim().chars().take(120).collect();
        }
        self.search_history.truncate(SEARCH_HISTORY);
        self.stage = self.stage.sanitized();
        self.lyric_look = self.lyric_look.sanitized();
        self.pinned.retain(|p| !p.kind.is_empty() && !p.id.is_empty() && !p.title.trim().is_empty());
        self.pinned.truncate(24);
        self.wave_look = WaveLook { form: if self.wave_look.form < WAVE_FORMS { self.wave_look.form } else { 0 }, print: self.wave_look.print.min(WAVE_PRINTS - 1) };
        self.home_look = self.home_look.sanitized();
        self.wave_tunes.retain(|id, t| {
            *t = t.sanitized();
            *t != WaveTune::of(id)
        });
        self
    }
}

const WAVE_DIVERSITY: [&str; 4] = ["default", "favorite", "discover", "popular"];
const WAVE_MOOD: [&str; 5] = ["all", "active", "fun", "calm", "sad"];
const WAVE_LANGUAGE: [&str; 4] = ["any", "russian", "not-russian", "without-words"];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct WaveTune {
    pub diversity: u8,
    pub mood: u8,
    pub language: u8,
}

impl WaveTune {
    pub fn of(id: &str) -> WaveTune {
        let mut t = WaveTune::default();
        let seeds: &[&str] = if id == "collection" { &["settingDiversity:favorite"] } else { crate::api::wave::preset(id).map(|p| p.seeds).unwrap_or(&[]) };
        for seed in seeds {
            let Some((knob, value)) = seed.split_once(':') else { continue };
            let at = |list: &[&str]| list.iter().position(|v| *v == value).unwrap_or(0) as u8;
            match knob {
                "settingDiversity" => t.diversity = at(&WAVE_DIVERSITY),
                "settingMoodEnergy" => t.mood = at(&WAVE_MOOD),
                "settingLanguage" => t.language = at(&WAVE_LANGUAGE),
                _ => {}
            }
        }
        t
    }

    pub fn applies(id: &str) -> bool {
        id == "collection" || crate::api::wave::preset(id).is_some_and(|p| p.station == "user:onyourwave")
    }

    fn sanitized(self) -> WaveTune {
        WaveTune {
            diversity: self.diversity.min(WAVE_DIVERSITY.len() as u8 - 1),
            mood: self.mood.min(WAVE_MOOD.len() as u8 - 1),
            language: self.language.min(WAVE_LANGUAGE.len() as u8 - 1),
        }
    }

    pub fn knobs(self) -> crate::api::WaveSettings {
        let t = self.sanitized();
        crate::api::WaveSettings {
            diversity: WAVE_DIVERSITY[usize::from(t.diversity)],
            mood_energy: WAVE_MOOD[usize::from(t.mood)],
            language: WAVE_LANGUAGE[usize::from(t.language)],
        }
    }
}

const WAVE_FORMS: u8 = 4;
const WAVE_PRINTS: u8 = 4;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct WaveLook {
    pub form: u8,
    pub print: u8,
}

const HOME_LOOK_V: u8 = 3;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct HomePlayerLook {
    pub cover_size: u8,
    pub bar_style: u8,
    pub show_peek: bool,
    pub show_progress: bool,
    pub show_waves: bool,
    #[serde(default)]
    pub v: u8,
}

impl Default for HomePlayerLook {
    fn default() -> Self {
        Self { cover_size: 1, bar_style: 0, show_peek: true, show_progress: true, show_waves: true, v: HOME_LOOK_V }
    }
}

impl HomePlayerLook {
    pub fn sanitized(self) -> Self {
        let bar_style = if self.v < HOME_LOOK_V && self.bar_style == 1 { 0 } else { self.bar_style.min(2) };
        Self { cover_size: self.cover_size.min(2), bar_style, v: HOME_LOOK_V, ..self }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum SnowStyle {
    Flakes,
    #[default]
    #[serde(alias = "Morph")]
    Mixed,
    Snow,
}

impl SnowStyle {
    pub fn shader_value(self) -> f32 {
        match self {
            SnowStyle::Flakes => 0.0,
            SnowStyle::Mixed => 1.0,
            SnowStyle::Snow => 2.0,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum SnowDensity {
    Light,
    #[default]
    Normal,
    Heavy,
}

impl SnowDensity {
    pub fn shader_value(self) -> f32 {
        match self {
            SnowDensity::Light => 0.22,
            SnowDensity::Normal => 0.42,
            SnowDensity::Heavy => 1.0,
        }
    }
}
