use rune::Icon;

macro_rules! icons {
    ($($name:ident => $body:literal;)*) => {
        $( pub static $name: Icon = Icon { name: concat!("glint-np-", stringify!($name)), view: 24.0, body: $body }; )*
    };
}

icons! {
    PLAY => r#"<path d="M8.1 5.9C8.1 4.6 9.5 3.9 10.6 4.6L19.1 10.3C20.0 10.9 20.0 13.1 19.1 13.7L10.6 19.4C9.5 20.1 8.1 19.4 8.1 18.1Z" fill="currentColor"/>"#;
    PAUSE => r#"<rect x="6.7" y="5.1" width="3.8" height="13.8" rx="1.9" fill="currentColor"/><rect x="13.5" y="5.1" width="3.8" height="13.8" rx="1.9" fill="currentColor"/>"#;
    NEXT => r#"<path d="M5 7.3C5 6.2 6.2 5.6 7.1 6.2L14.2 11.1C14.9 11.6 14.9 12.4 14.2 12.9L7.1 17.8C6.2 18.4 5 17.8 5 16.7Z" fill="currentColor"/><rect x="16.4" y="5.8" width="2.6" height="12.4" rx="1.3" fill="currentColor"/>"#;
    PREV => r#"<path d="M19 7.3C19 6.2 17.8 5.6 16.9 6.2L9.8 11.1C9.1 11.6 9.1 12.4 9.8 12.9L16.9 17.8C17.8 18.4 19 17.8 19 16.7Z" fill="currentColor"/><rect x="5" y="5.8" width="2.6" height="12.4" rx="1.3" fill="currentColor"/>"#;
    SHUFFLE => r#"<path d="M4 7.5H6.2C8.4 7.5 9.7 8.5 11 10.4L13 13.6C14.3 15.5 15.6 16.5 17.8 16.5H20M4 16.5H6.2C7.6 16.5 8.6 16 9.5 15.1M14.5 8.9C15.4 8 16.4 7.5 17.8 7.5H20" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" fill="none"/><path d="M17.8 5.3L20 7.5L17.8 9.7M17.8 14.3L20 16.5L17.8 18.7" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#;
    REPEAT => r#"<path d="M5 12V10.6C5 8.3 6.8 6.5 9.1 6.5H18.5M19 12V13.4C19 15.7 17.2 17.5 14.9 17.5H5.5" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" fill="none"/><path d="M16.3 4.3L18.5 6.5L16.3 8.7M7.7 15.3L5.5 17.5L7.7 19.7" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#;
    REPEAT_ONE => r#"<path d="M5 12V10.6C5 8.3 6.8 6.5 9.1 6.5H18.5M19 12V13.4C19 15.7 17.2 17.5 14.9 17.5H5.5" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" fill="none"/><path d="M16.3 4.3L18.5 6.5L16.3 8.7M7.7 15.3L5.5 17.5L7.7 19.7" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" fill="none"/><path d="M11 10.5L12.3 9.7V14.3" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#;
    HEART => r#"<path d="M12 20.3C12 20.3 3.1 15.5 3.1 9.1C3.1 6.3 5.2 4.1 7.8 4.1C9.5 4.1 11.0 5.1 12 6.6C13.0 5.1 14.5 4.1 16.2 4.1C18.8 4.1 20.9 6.3 20.9 9.1C20.9 15.5 12 20.3 12 20.3Z" stroke="currentColor" stroke-width="1.75" stroke-linejoin="round" fill="none"/>"#;
    HEART_FILL => r#"<path d="M12 20.3C12 20.3 3.1 15.5 3.1 9.1C3.1 6.3 5.2 4.1 7.8 4.1C9.5 4.1 11.0 5.1 12 6.6C13.0 5.1 14.5 4.1 16.2 4.1C18.8 4.1 20.9 6.3 20.9 9.1C20.9 15.5 12 20.3 12 20.3Z" fill="currentColor" stroke="currentColor" stroke-width="1.75" stroke-linejoin="round"/>"#;
    DISLIKE => r#"<path d="M12 20.3C12 20.3 3.1 15.5 3.1 9.1C3.1 6.3 5.2 4.1 7.8 4.1C9.5 4.1 11.0 5.1 12 6.6C13.0 5.1 14.5 4.1 16.2 4.1C18.8 4.1 20.9 6.3 20.9 9.1C20.9 15.5 12 20.3 12 20.3Z" stroke="currentColor" stroke-width="1.75" stroke-linejoin="round" fill="none"/><path d="M12 6.6L10.6 10.2L13.4 12.4L11.6 16.1" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#;
    VOLUME => r#"<path d="M3.4 9.5C3.4 8.8 3.9 8.3 4.6 8.3H7.0L10.7 5.2C11.5 4.6 12.6 5.1 12.6 6.1V17.9C12.6 18.9 11.5 19.4 10.7 18.8L7.0 15.7H4.6C3.9 15.7 3.4 15.2 3.4 14.5Z" stroke="currentColor" stroke-width="1.75" stroke-linejoin="round" fill="none"/><path d="M15.8 9.2C16.6 10.0 17.0 11.0 17.0 12.0C17.0 13.0 16.6 14.0 15.8 14.8M18.6 6.7C20.0 8.2 20.7 10.0 20.7 12.0C20.7 14.0 20.0 15.8 18.6 17.3" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" fill="none"/>"#;
    VOLUME_LOW => r#"<path d="M5.2 9.5C5.2 8.8 5.7 8.3 6.4 8.3H8.8L12.5 5.2C13.3 4.6 14.4 5.1 14.4 6.1V17.9C14.4 18.9 13.3 19.4 12.5 18.8L8.8 15.7H6.4C5.7 15.7 5.2 15.2 5.2 14.5Z" stroke="currentColor" stroke-width="1.75" stroke-linejoin="round" fill="none"/><path d="M17.6 9.2C18.4 10.0 18.8 11.0 18.8 12.0C18.8 13.0 18.4 14.0 17.6 14.8" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" fill="none"/>"#;
    VOLUME_MUTE => r#"<path d="M3.5 9.5C3.5 8.8 4.0 8.3 4.7 8.3H7.1L10.8 5.2C11.6 4.6 12.7 5.1 12.7 6.1V17.9C12.7 18.9 11.6 19.4 10.8 18.8L7.1 15.7H4.7C4.0 15.7 3.5 15.2 3.5 14.5Z" stroke="currentColor" stroke-width="1.75" stroke-linejoin="round" fill="none"/><path d="M16.2 9.7L20.5 14.3M20.5 9.7L16.2 14.3" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" fill="none"/>"#;
    LYRICS => r#"<path d="M4.0 5.3H14.8M9.4 5.3V13.8M13.8 9.9H20.0M13.8 13.8H20.0M9.4 18.6H20.0" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" fill="none"/>"#;
    QUEUE => r#"<path d="M4.2 5.4H19.8M4.2 10.7H19.8M4.2 16.0H11.5" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" fill="none"/><path d="M15.0 13.4C15.0 12.8 15.7 12.4 16.2 12.7L19.8 15.0C20.3 15.3 20.3 16.1 19.8 16.4L16.2 18.7C15.7 19.0 15.0 18.6 15.0 18.0Z" fill="currentColor"/>"#;
    MORE => r#"<circle cx="6" cy="12" r="1.7" fill="currentColor"/><circle cx="12" cy="12" r="1.7" fill="currentColor"/><circle cx="18" cy="12" r="1.7" fill="currentColor"/>"#;
    MINI => r#"<rect x="3.8" y="5" width="16.4" height="14" rx="3.4" stroke="currentColor" stroke-width="1.7" fill="none"/><rect x="11.6" y="11.6" width="5.8" height="4.6" rx="1.4" fill="currentColor"/>"#;
    EXPAND => r#"<path d="M13.8 4.5H19.5V10.2M19 5L12.6 11.4" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" fill="none"/><path d="M10.4 4.5H8C6.1 4.5 4.5 6.1 4.5 8V16C4.5 17.9 6.1 19.5 8 19.5H16C17.9 19.5 19.5 17.9 19.5 16V13.6" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" fill="none"/>"#;
    LAYOUT => r#"<rect x="4.5" y="4.5" width="15" height="6.4" rx="2.2" stroke="currentColor" stroke-width="1.7" fill="none"/><rect x="4.5" y="13.1" width="15" height="6.4" rx="2.2" stroke="currentColor" stroke-width="1.7" fill="none"/>"#;
    PIN => r#"<path d="M8.6 4.5H15.4M9.9 4.5V8.9L7.6 12.4C7.3 12.9 7.6 13.5 8.2 13.5H15.8C16.4 13.5 16.7 12.9 16.4 12.4L14.1 8.9V4.5" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" fill="none"/><path d="M12 13.5V19.5" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" fill="none"/>"#;
    PIN_OFF => r#"<path d="M8.6 4.5H15.4M9.9 4.5V8.9L7.6 12.4C7.3 12.9 7.6 13.5 8.2 13.5H15.8C16.4 13.5 16.7 12.9 16.4 12.4L14.1 8.9V4.5" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" fill="none"/><path d="M12 13.5V19.5M4.5 4.5L19.5 19.5" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" fill="none"/>"#;
    CLOSE => r#"<path d="M6.5 6.5L17.5 17.5M17.5 6.5L6.5 17.5" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" fill="none"/>"#;
    NOTE => r#"<path d="M9.4 17.2V7C9.4 6.4 9.8 5.9 10.4 5.8L17.4 4.6C18 4.5 18.6 5 18.6 5.6V15.2M9.4 9.6L18.6 8" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" fill="none"/><circle cx="7.2" cy="17.2" r="2.2" stroke="currentColor" stroke-width="1.7" fill="none"/><circle cx="16.4" cy="15.2" r="2.2" stroke="currentColor" stroke-width="1.7" fill="none"/>"#;
    QUALITY_SAVER => r#"<rect x="2.4" y="5.2" width="19.2" height="13.6" rx="3.6" stroke="currentColor" stroke-width="1.55" fill="none"/><path d="M6.8 8.9V15.1H10.3" stroke="currentColor" stroke-width="1.45" stroke-linecap="round" stroke-linejoin="round" fill="none"/><rect x="12.7" y="8.9" width="4.5" height="6.2" rx="2.0" stroke="currentColor" stroke-width="1.45" fill="none"/><path d="M15.7 13.7L17.6 15.6" stroke="currentColor" stroke-width="1.45" stroke-linecap="round" fill="none"/>"#;
    QUALITY_BALANCED => r#"<rect x="2.4" y="5.2" width="19.2" height="13.6" rx="3.6" stroke="currentColor" stroke-width="1.55" fill="none"/><path d="M10.4 9.7C10.1 9.1 9.5 8.8 8.6 8.8C7.4 8.8 6.6 9.5 6.6 10.4C6.6 11.3 7.3 11.7 8.6 12.0C9.8 12.3 10.6 12.7 10.6 13.7C10.6 14.6 9.8 15.2 8.5 15.2C7.6 15.2 6.8 14.9 6.4 14.3" stroke="currentColor" stroke-width="1.45" stroke-linecap="round" fill="none"/><rect x="12.8" y="8.9" width="4.5" height="6.2" rx="2.0" stroke="currentColor" stroke-width="1.45" fill="none"/><path d="M15.8 13.7L17.7 15.6" stroke="currentColor" stroke-width="1.45" stroke-linecap="round" fill="none"/>"#;
    QUALITY_BEST => r#"<rect x="2.4" y="5.2" width="19.2" height="13.6" rx="3.6" stroke="currentColor" stroke-width="1.55" fill="none"/><path d="M6.6 8.9V15.1M10.5 8.9V15.1M6.6 12.0H10.5" stroke="currentColor" stroke-width="1.45" stroke-linecap="round" fill="none"/><rect x="12.8" y="8.9" width="4.5" height="6.2" rx="2.0" stroke="currentColor" stroke-width="1.45" fill="none"/><path d="M15.8 13.7L17.7 15.6" stroke="currentColor" stroke-width="1.45" stroke-linecap="round" fill="none"/>"#;
}

pub fn quality_icon(q: crate::store::QualityPref) -> &'static Icon {
    use crate::store::QualityPref;
    match q {
        QualityPref::Saver => &QUALITY_SAVER,
        QualityPref::Balanced => &QUALITY_BALANCED,
        QualityPref::Best => &QUALITY_BEST,
    }
}

pub fn quality_label(q: crate::store::QualityPref) -> crate::i18n::S {
    use crate::i18n::S;
    use crate::store::QualityPref;
    match q {
        QualityPref::Saver => S::QualitySaver,
        QualityPref::Balanced => S::QualityBalanced,
        QualityPref::Best => S::QualityBest,
    }
}
