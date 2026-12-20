#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Stage {
    #[default]
    Idle,
    Recording,
    Transcribing,
}

#[derive(Default)]
pub struct Session {
    pub stage: Stage,
    auto_insert: bool,
}

impl Session {
    pub fn begin(&mut self, has_target: bool) {
        self.stage = Stage::Recording;
        self.auto_insert = has_target;
    }

    pub fn observe(&mut self, target_unchanged: bool) {
        self.auto_insert &= target_unchanged;
    }

    pub fn finish(&mut self, by_hotkey: bool) {
        self.observe(by_hotkey);
        self.stage = Stage::Transcribing;
    }

    pub fn complete(&mut self) -> bool {
        let completed = self.stage == Stage::Transcribing && self.auto_insert;
        *self = Self::default();
        completed
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_one_completed_hotkey_dictation_can_type() {
        let mut s = Session::default();
        s.begin(true);
        assert!(!s.complete());
        s.begin(true);
        s.finish(false);
        assert!(!s.complete());
        s.begin(false);
        s.finish(true);
        assert!(!s.complete());
        s.begin(true);
        s.finish(true);
        assert!(s.complete());
        assert!(!s.complete());
    }

    #[test]
    fn switching_windows_and_back_never_restores_auto_insert() {
        let mut s = Session::default();
        s.begin(true);
        s.observe(false);
        s.observe(true);
        s.finish(true);
        assert!(!s.complete());
        assert_eq!(s.stage, Stage::Idle);
    }
}
