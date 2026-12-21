use std::sync::Mutex;

use rune::{Haptic, ImpactStrength, Tx};

static PENDING: Mutex<Option<Haptic>> = Mutex::new(None);

fn queue(h: Haptic) {
    if let Ok(mut p) = PENDING.lock() {
        *p = Some(h);
    }
}

pub fn drain_to(tx: &mut Tx) {
    if let Ok(mut p) = PENDING.lock()
        && let Some(h) = p.take()
    {
        tx.haptic(h);
    }
}

#[inline]
pub fn tick() {
    queue(Haptic::Selection);
    vibrate(14, 150);
}

#[inline]
pub fn light() {
    queue(Haptic::Impact(ImpactStrength::Light));
    vibrate(22, 195);
}

#[inline]
pub fn medium() {
    queue(Haptic::Impact(ImpactStrength::Medium));
    vibrate(32, 240);
}

#[inline]
pub fn heavy() {
    queue(Haptic::Impact(ImpactStrength::Heavy));
    vibrate(46, 255);
}

#[cfg(target_os = "android")]
fn vibrate(duration_ms: i32, amplitude: i32) {
    crate::platform::sys::android::vibrate(duration_ms, amplitude);
}

#[cfg(not(target_os = "android"))]
#[inline]
fn vibrate(_duration_ms: i32, _amplitude: i32) {}
