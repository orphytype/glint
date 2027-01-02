use crate::audio::source::{AudioData, Track};
use crate::audio::{AudioError, LoadHint};

const RANGE_DB: f32 = 20.0;
const MAX_UNKNOWN_BLOCKS: usize = 16_384;

pub fn waveform(audio: impl Into<AudioData>, hint: &LoadHint, n: usize) -> Result<Vec<f32>, AudioError> {
    let n = n.max(1);
    let track = Track::open_sync(1, audio.into(), hint)?;
    let (channels, rate) = (track.channels.max(1), track.rate.max(1));
    let block_frames = (rate as usize / 100).max(1);
    let block = block_frames * channels;
    let mut chunk: Vec<f32> = Vec::with_capacity(block);
    let inv_ch = 1.0 / channels as f32;

    let sum_sq_chunk = |samples: &[f32]| -> (f64, usize) {
        if channels == 2 {
            let frames = samples.len() / 2;
            (crate::zerolang_dsp::stereo_sum_sq_f32(samples, frames), frames)
        } else if channels == 1 {
            let mut sum = 0.0f64;
            for &s in samples {
                sum += f64::from(s * s);
            }
            (sum, samples.len())
        } else {
            let mut sum = 0.0f64;
            let mut frames = 0usize;
            for fr in samples.chunks_exact(channels) {
                let mut acc = 0.0f32;
                for &s in fr {
                    acc += s;
                }
                let m = acc * inv_ch;
                sum += f64::from(m * m);
                frames += 1;
            }
            (sum, frames)
        }
    };

    let slices: Vec<f32> = if let Some(total_frames) = track.duration.map(|d| (d.as_secs_f64() * f64::from(rate)).round() as u64).filter(|&f| f > 0) {
        let mut buckets: Vec<(f64, u32, f32)> = vec![(0.0, 0, 0.0); n];
        let mut frames_seen = 0u64;
        let mut any = false;
        let mut push_block = |rms: f32, at_frame: u64| {
            let k = ((at_frame.saturating_mul(n as u64)) / total_frames).min((n - 1) as u64) as usize;
            let b = &mut buckets[k];
            b.0 += f64::from(rms * rms);
            b.1 += 1;
            b.2 = b.2.max(rms);
            any = true;
        };
        for s in track.samples() {
            chunk.push(s);
            if chunk.len() == block {
                let (sum, cnt) = sum_sq_chunk(&chunk);
                frames_seen += cnt as u64;
                if cnt > 0 {
                    let rms = (sum / cnt as f64).sqrt() as f32;
                    push_block(rms, frames_seen.saturating_sub((cnt / 2) as u64));
                }
                chunk.clear();
            }
        }
        if !chunk.is_empty() {
            let (sum, cnt) = sum_sq_chunk(&chunk);
            frames_seen += cnt as u64;
            if cnt > 0 {
                let rms = (sum / cnt as f64).sqrt() as f32;
                push_block(rms, frames_seen.saturating_sub((cnt / 2) as u64));
            }
        }
        if !any {
            return Err(AudioError::Decode("the audio has no samples".into()));
        }
        buckets
            .iter()
            .map(|&(sum_sq, cnt, peak)| {
                if cnt == 0 {
                    0.0
                } else {
                    let mean = (sum_sq / f64::from(cnt)).sqrt() as f32;
                    0.75 * mean + 0.25 * peak
                }
            })
            .collect()
    } else {
        let mut blocks: Vec<(f32, f32)> = Vec::new();
        let mut stride = 1usize;
        let mut sum = 0.0f64;
        let mut count = 0usize;
        let mut in_blocks = 0usize;
        let push = |blocks: &mut Vec<(f32, f32)>, stride: &mut usize, rms: f32| {
            blocks.push((rms, rms));
            if blocks.len() >= MAX_UNKNOWN_BLOCKS {
                let pairs = blocks.len() / 2;
                for p in 0..pairs {
                    let (m0, p0) = blocks[p * 2];
                    let (m1, p1) = blocks[p * 2 + 1];
                    blocks[p] = (((m0 * m0 + m1 * m1) * 0.5).sqrt(), p0.max(p1));
                }
                blocks.truncate(pairs);
                *stride = stride.saturating_mul(2);
            }
        };
        for s in track.samples() {
            chunk.push(s);
            if chunk.len() == block {
                let (s_sq, cnt) = sum_sq_chunk(&chunk);
                sum += s_sq;
                count += cnt;
                in_blocks += 1;
                chunk.clear();
                if in_blocks >= stride {
                    if count > 0 {
                        push(&mut blocks, &mut stride, (sum / count as f64).sqrt() as f32);
                    }
                    (sum, count, in_blocks) = (0.0, 0, 0);
                }
            }
        }
        if !chunk.is_empty() {
            let (s_sq, cnt) = sum_sq_chunk(&chunk);
            sum += s_sq;
            count += cnt;
        }
        if count > 0 {
            push(&mut blocks, &mut stride, (sum / count as f64).sqrt() as f32);
        }
        if blocks.is_empty() {
            return Err(AudioError::Decode("the audio has no samples".into()));
        }
        (0..n)
            .map(|k| {
                let a = k * blocks.len() / n;
                let b = ((k + 1) * blocks.len() / n).max(a + 1).min(blocks.len());
                let part = &blocks[a.min(blocks.len() - 1)..b];
                let mean = (part.iter().map(|(m, _)| m * m).sum::<f32>() / part.len() as f32).sqrt();
                let peak = part.iter().map(|&(_, p)| p).fold(0.0, f32::max);
                0.75 * mean + 0.25 * peak
            })
            .collect()
    };

    let top = slices.iter().copied().fold(0.0, f32::max).max(1e-6);
    Ok(slices
        .iter()
        .map(|v| {
            let db = 20.0 * (v.max(1e-9) / top).log10();
            ((db + RANGE_DB) / RANGE_DB).clamp(0.0, 1.0).powi(3)
        })
        .collect())
}
