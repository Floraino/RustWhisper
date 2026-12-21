use super::{CHUNK, RATE};

pub(super) const SEARCH: usize = 4 * RATE;
const FRAME: usize = RATE / 50;
const MIN_PAUSE: usize = 13 * FRAME;
const QUIET_POWER: f32 = 0.008 * 0.008;

pub(super) fn near_target(audio: &[f32]) -> usize {
    let start = CHUNK - SEARCH;
    let end = audio.len().min(CHUNK + SEARCH);
    let (frames, _) = audio[start..end].as_chunks::<FRAME>();
    let quiet = frames.iter().map(|frame| {
        frame.iter().map(|&sample| sample * sample).sum::<f32>() < QUIET_POWER * FRAME as f32
    });
    let mut quiet_since = None;
    let mut best: Option<usize> = None;
    for (index, is_quiet) in quiet.chain(std::iter::once(false)).enumerate() {
        let at = start + index * FRAME;
        if is_quiet {
            quiet_since.get_or_insert(at);
        } else if let Some(first) = quiet_since.take()
            && at - first >= MIN_PAUSE
        {
            // Stay close to the usual cut even when the recording has a long quiet passage.
            let cut = CHUNK.clamp(first, at);
            if best.is_none_or(|previous| cut.abs_diff(CHUNK) < previous.abs_diff(CHUNK)) {
                best = Some(cut);
            }
        }
    }
    best.unwrap_or(CHUNK)
}
