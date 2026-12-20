//! Ambient decorative bug/butterfly overlay on the Home garden stage.

use crate::fx::{self, Slot as _};
use rune::{El, Transition, Tx, el};

use crate::app::State;

/// Layout keys that butterflies perch on or steer around when enabled in Settings.
pub fn bug_spots(_s: &State) -> Vec<(String, bool)> {
    vec![("hm-cover".to_owned(), false), ("hm-source".to_owned(), false), ("hm-control-bar".to_owned(), false), ("hm-track-title".to_owned(), false)]
}

pub(in crate::ui::pages) fn bug_layer(s: &State) -> El {
    let mut layer = el().key("bug-layer").pin(Some(-24.0), Some(-24.0), Some(-24.0), Some(-24.0)).transition(Transition::none());
    for (i, b) in s.swarm.bugs.iter().enumerate() {
        let side = b.boxed();
        layer = layer.child(
            el().key(format!("bug-{}-{i}", s.swarm.seed))
                .absolute(0.0, 0.0)
                .size(side, side)
                .live_offset(&b.off)
                .live_scale(&b.scale)
                .transition(Transition::none())
                .fx(fx::BUTTERFLY)
                .fx_data([i as f32, b.seed, b.hue, 0.0])
                .on_press(move |s: &mut State, tx: &mut Tx| {
                    s.swarm.scare(i, s.now);
                    tx.wake_after(std::time::Duration::from_millis(16));
                }),
        );
    }
    layer
}
