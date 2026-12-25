use std::sync::Mutex;
use std::time::{Duration, Instant};

use rune::{Haptic, HapticOutcome, ImpactStrength, Tx};

#[cfg(not(target_os = "android"))]
static PENDING: Mutex<Option<Haptic>> = Mutex::new(None);
static LAST: Mutex<Option<(Instant, u8)>> = Mutex::new(None);

const DEBOUNCE: Duration = Duration::from_millis(18);

fn allow(rank: u8) -> bool {
    let now = Instant::now();
    if let Ok(mut last) = LAST.lock() {
        if let Some((t, prev_rank)) = *last
            && now.duration_since(t) < DEBOUNCE
            && rank <= prev_rank
        {
            return false;
        }
        *last = Some((now, rank));
    }
    true
}

#[cfg(not(target_os = "android"))]
fn emit(h: Haptic, rank: u8, _android_kind: i32) {
    if !allow(rank) {
        return;
    }
    if let Ok(mut p) = PENDING.lock() {
        *p = Some(h);
    }
}

#[cfg(target_os = "android")]
fn emit(_h: Haptic, rank: u8, android_kind: i32) {
    if !allow(rank) {
        return;
    }
    // On Android we drive VibrationEffect directly via GlintApp to avoid double-firing with Rune's View haptic.
    crate::platform::sys::android::haptic_effect(android_kind);
}

#[cfg(not(target_os = "android"))]
pub fn drain_to(tx: &mut Tx) {
    if let Ok(mut p) = PENDING.lock()
        && let Some(h) = p.take()
    {
        tx.haptic(h);
    }
}

#[cfg(target_os = "android")]
pub fn drain_to(_tx: &mut Tx) {}

#[inline]
pub fn tick() {
    emit(Haptic::Selection, 0, 0);
}

#[inline]
pub fn light() {
    emit(Haptic::Impact(ImpactStrength::Light), 1, 1);
}

#[inline]
pub fn medium() {
    emit(Haptic::Impact(ImpactStrength::Medium), 2, 2);
}

#[inline]
pub fn heavy() {
    emit(Haptic::Impact(ImpactStrength::Heavy), 3, 3);
}

#[inline]
pub fn success() {
    emit(Haptic::Notify(HapticOutcome::Success), 4, 4);
}
