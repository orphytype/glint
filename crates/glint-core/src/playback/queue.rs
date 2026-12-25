use std::collections::HashSet;

use crate::api::Track;

pub fn next_playable_index(queue: &[Track], from: usize, wrap: bool, mut is_disliked: impl FnMut(&str) -> bool) -> Option<usize> {
    if let Some(j) = (from + 1..queue.len()).find(|&j| !is_disliked(&queue[j].id)) {
        return Some(j);
    }
    if wrap {
        return (0..from.min(queue.len())).find(|&j| !is_disliked(&queue[j].id));
    }
    None
}

pub fn prev_playable_index(queue: &[Track], from: usize, wrap: bool, mut is_disliked: impl FnMut(&str) -> bool) -> Option<usize> {
    if let Some(j) = (0..from.min(queue.len())).rev().find(|&j| !is_disliked(&queue[j].id)) {
        return Some(j);
    }
    if wrap && from + 1 < queue.len() {
        return (from + 1..queue.len()).rev().find(|&j| !is_disliked(&queue[j].id));
    }
    None
}

/// Inserts `track` immediately after `index`, removing any existing upcoming duplicates of the same track.
pub fn insert_next(queue: &mut Vec<Track>, original: &mut Vec<Track>, index: Option<usize>, track: Track) {
    let at = index.map_or(0, |i| i + 1).min(queue.len());
    let mut j = at;
    while j < queue.len() {
        if queue[j].same_track(&track) {
            queue.remove(j);
        } else {
            j += 1;
        }
    }
    queue.insert(at, track.clone());
    if !original.iter().any(|t| t.same_track(&track)) {
        original.push(track);
    }
}

/// Moves the track at `idx` to play immediately after `*index`, deduplicating upcoming copies.
/// Returns `true` if the queue order actually changed.
pub fn move_to_next(queue: &mut Vec<Track>, original: &mut Vec<Track>, index: &mut Option<usize>, idx: usize) -> bool {
    let Some(mut cur) = *index else { return false };
    if idx >= queue.len() || idx == cur {
        return false;
    }
    if idx == cur + 1 {
        return false;
    }
    let track = queue.remove(idx);
    if idx < cur {
        cur -= 1;
        *index = Some(cur);
    }
    let at = (cur + 1).min(queue.len());
    let mut j = at;
    while j < queue.len() {
        if queue[j].same_track(&track) {
            queue.remove(j);
        } else {
            j += 1;
        }
    }
    queue.insert(at, track.clone());
    if !original.iter().any(|t| t.same_track(&track)) {
        original.push(track);
    }
    true
}

/// Inserts `tracks` either right after `index` (`next = true`) or at the end (`next = false`),
/// removing any upcoming duplicates of the incoming tracks.
pub fn insert_many(queue: &mut Vec<Track>, original: &mut Vec<Track>, index: Option<usize>, tracks: Vec<Track>, next: bool) {
    let after = index.map_or(0, |i| i + 1).min(queue.len());
    let incoming: HashSet<&str> = tracks.iter().map(|t| t.id.as_str()).collect();
    let mut j = after;
    while j < queue.len() {
        if incoming.contains(queue[j].id.as_str()) {
            queue.remove(j);
        } else {
            j += 1;
        }
    }
    let at = if next { after } else { queue.len() };
    queue.splice(at..at, tracks.iter().cloned());
    for t in tracks {
        if !original.iter().any(|x| x.same_track(&t)) {
            original.push(t);
        }
    }
}

/// Appends `track` to the end of `queue`, removing any existing upcoming copies after `index`.
pub fn push_last(queue: &mut Vec<Track>, original: &mut Vec<Track>, index: Option<usize>, track: Track) {
    let after = index.map_or(0, |i| i + 1).min(queue.len());
    let mut j = after;
    while j < queue.len() {
        if queue[j].same_track(&track) {
            queue.remove(j);
        } else {
            j += 1;
        }
    }
    queue.push(track.clone());
    if !original.iter().any(|t| t.same_track(&track)) {
        original.push(track);
    }
}

/// Removes the track at `i` (refusing to remove the active `*index`) and updates `*index`.
pub fn remove_at(queue: &mut Vec<Track>, original: &mut Vec<Track>, index: &mut Option<usize>, i: usize) -> Option<Track> {
    if Some(i) == *index || i >= queue.len() {
        return None;
    }
    let gone = queue.remove(i);
    if let Some(cur) = *index
        && i < cur
    {
        *index = Some(cur - 1);
    }
    if !queue.iter().any(|t| t.same_track(&gone)) {
        original.retain(|t| !t.same_track(&gone));
    }
    Some(gone)
}

/// Restores a previously removed track at `at` and shifts `*index` if needed.
pub fn restore_at(queue: &mut Vec<Track>, original: &mut Vec<Track>, index: &mut Option<usize>, track: Track, at: usize) {
    let at = at.min(queue.len());
    queue.insert(at, track.clone());
    if let Some(cur) = *index
        && at <= cur
    {
        *index = Some(cur + 1);
    }
    if !original.iter().any(|t| t.same_track(&track)) {
        original.push(track);
    }
}

/// Truncates everything after `*index` and prunes `original` to the remaining tracks.
/// Returns `true` if any upcoming tracks were removed.
pub fn clear_up_next(queue: &mut Vec<Track>, original: &mut Vec<Track>, index: Option<usize>) -> bool {
    let Some(cur) = index else { return false };
    if cur + 1 >= queue.len() {
        return false;
    }
    queue.truncate(cur + 1);
    let kept: HashSet<&str> = queue.iter().map(|t| t.id.as_str()).collect();
    original.retain(|t| kept.contains(t.id.as_str()));
    true
}

/// Reorders a track from `from` to `to`, remapping `*index` so the active track stays active.
pub fn reorder(queue: &mut Vec<Track>, index: &mut Option<usize>, from: usize, to: usize) -> bool {
    if from == to || from >= queue.len() || to >= queue.len() {
        return false;
    }
    let item = queue.remove(from);
    queue.insert(to, item);
    *index = index.map(|idx| {
        if idx == from {
            to
        } else if from < idx && idx <= to {
            idx - 1
        } else if to <= idx && idx < from {
            idx + 1
        } else {
            idx
        }
    });
    true
}
