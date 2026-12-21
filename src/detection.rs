#[cfg(windows)]
mod native;

#[cfg(windows)]
pub use native::external_mic;

#[cfg(not(windows))]
pub fn external_mic() -> Option<bool> {
    None
}

use std::time::{Duration, Instant};

const PROMPT_DELAY: Duration = Duration::from_secs(2);
const IDLE_RESET: Duration = Duration::from_secs(60);
const DISMISS_DELAY: Duration = Duration::from_secs(300);
const POLL_GAP: Duration = Duration::from_secs(5);
const MIN_CALL: Duration = Duration::from_secs(30);
const RELEASE_CONFIRM: Duration = Duration::from_secs(5);
const SILENCE: Duration = Duration::from_secs(60);

fn interrupted(previous: &mut Option<Instant>, now: Instant) -> bool {
    previous
        .replace(now)
        .is_some_and(|t| now < t || now.duration_since(t) > POLL_GAP)
}

#[derive(Default)]
pub struct Detector {
    previous: Option<Instant>,
    active_since: Option<Instant>,
    idle_since: Option<Instant>,
    prompted: bool,
    dismissed_at: Option<Instant>,
}

impl Detector {
    /// Returns an invitation to ask, never permission to record.
    pub fn observe(&mut self, now: Instant, active: Option<bool>, blocked: bool) -> bool {
        if interrupted(&mut self.previous, now) || blocked || active.is_none() {
            self.active_since = None;
            self.idle_since = None;
        }
        if blocked || active.is_none() {
            return false;
        }
        if active == Some(false) {
            self.active_since = None;
            if now.duration_since(*self.idle_since.get_or_insert(now)) >= IDLE_RESET {
                self.prompted = false;
            }
            return false;
        }
        self.idle_since = None;
        if self.prompted
            || self
                .dismissed_at
                .is_some_and(|t| now.duration_since(t) < DISMISS_DELAY)
        {
            return false;
        }
        self.prompted = now.duration_since(*self.active_since.get_or_insert(now)) >= PROMPT_DELAY;
        self.prompted
    }

    pub fn dismiss(&mut self, now: Instant) {
        *self = Self {
            dismissed_at: Some(now),
            ..Self::default()
        };
    }
}

/// One eligible call with a live system channel. Reset on pause or source change.
#[derive(Default)]
pub struct AutoEnd {
    previous: Option<Instant>,
    held_since: Option<Instant>,
    released: bool,
    quiet_since: Option<Instant>,
    stopped: bool,
}

impl AutoEnd {
    pub fn tick(
        &mut self,
        now: Instant,
        external: Option<bool>,
        mic_audible: bool,
        system_audible: bool,
        mic_muted: bool,
    ) -> bool {
        if self.stopped {
            return false;
        }
        if interrupted(&mut self.previous, now) {
            // A sleeping computer provides no evidence of silence or an ongoing call.
            self.held_since = None;
            self.released = false;
            self.quiet_since = None;
        }
        if external == Some(true) {
            self.held_since.get_or_insert(now);
            self.released = false;
            self.quiet_since = None;
            return false;
        }
        if let Some(start) = self.held_since.take() {
            self.released = external == Some(false) && now.duration_since(start) >= MIN_CALL;
        }
        if self.released && external.is_none() {
            self.released = false;
            self.quiet_since = None;
        }

        // Room noise is irrelevant after confirmed release. Remote speech always wins.
        if system_audible || (!self.released && (mic_audible || mic_muted)) {
            self.quiet_since = None;
            return false;
        }
        let limit = if self.released {
            RELEASE_CONFIRM
        } else {
            SILENCE
        };
        self.stopped = now.duration_since(*self.quiet_since.get_or_insert(now)) >= limit;
        self.stopped
    }
}

#[cfg(test)]
mod tests;
