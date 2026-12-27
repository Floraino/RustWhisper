#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Stage {
    #[default]
    Idle,
    Recording,
    Transcribing,
    Review,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Choice {
    #[default]
    Review,
    Save,
    Copy,
    Paste,
    Send,
}

#[derive(Default)]
pub struct Session {
    pub stage: Stage,
    pub id: u64,
    pub can_insert: bool,
    pub from_key: bool,
    choice: Choice,
}

impl Session {
    pub fn begin(&mut self, has_target: bool, from_key: bool) {
        self.id += 1;
        self.stage = Stage::Recording;
        self.can_insert = has_target;
        self.from_key = from_key;
    }

    pub fn key_stops(&self, down: bool, hold: bool) -> bool {
        self.stage == Stage::Recording && if hold { self.from_key && !down } else { down }
    }

    pub fn observe(&mut self, unchanged: bool) {
        self.can_insert &= unchanged;
    }

    pub fn stop(&mut self, choice: Choice) {
        self.choice = choice;
        self.stage = Stage::Transcribing;
    }

    pub fn preview_for(&self, id: u64) -> bool {
        self.stage == Stage::Recording && id == self.id
    }

    pub fn require_copy(&mut self) {
        self.can_insert = false;
        if matches!(self.choice, Choice::Paste | Choice::Send) {
            self.choice = Choice::Review;
        }
    }

    /// A pessoa precisa conferir antes, qualquer que tenha sido o comando que encerrou a fala.
    pub fn propose(&mut self) {
        self.choice = Choice::Review;
        self.stage = Stage::Review;
    }

    pub fn recognized(&mut self) -> Option<Choice> {
        if self.stage != Stage::Transcribing {
            return None;
        }
        self.stage = Stage::Review;
        self.accept(self.choice)
    }

    pub fn accept(&mut self, choice: Choice) -> Option<Choice> {
        if self.stage != Stage::Review || choice == Choice::Review {
            return None;
        }
        let allowed = self.can_insert;
        self.cancel();
        Some(match choice {
            Choice::Paste | Choice::Send if !allowed => Choice::Save,
            other => other,
        })
    }

    pub fn cancel(&mut self) {
        *self = Self {
            id: self.id,
            ..Self::default()
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shortcut_stops_on_correct_edge() {
        let mut s = Session::default();
        s.begin(true, true);
        assert!(s.key_stops(true, false));
        assert!(!s.key_stops(false, false));
        assert!(s.key_stops(false, true));
        assert!(!s.key_stops(true, true));
        s.begin(true, false);
        assert!(!s.key_stops(false, true));
        s.stop(Choice::Review);
        assert!(!s.key_stops(true, false));
    }

    #[test]
    fn review_is_not_an_insert_and_only_send_can_request_enter() {
        let mut s = Session::default();
        s.begin(true, false);
        s.stop(Choice::Review);
        assert_eq!(s.recognized(), None);
        assert_eq!(s.stage, Stage::Review);
        assert_eq!(s.accept(Choice::Send), Some(Choice::Send));
        assert_eq!(s.accept(Choice::Send), None);
        s.begin(true, true);
        s.stop(Choice::Paste);
        assert_eq!(s.recognized(), Some(Choice::Paste));
        assert_eq!(s.recognized(), None);
    }

    #[test]
    fn a_proposal_always_waits_for_a_new_command() {
        for choice in [Choice::Paste, Choice::Send, Choice::Copy, Choice::Save] {
            let mut s = Session::default();
            s.begin(true, true);
            s.stop(choice);
            s.propose();
            assert_eq!(s.stage, Stage::Review);
            assert_eq!(s.recognized(), None);
            assert_eq!(s.accept(Choice::Send), Some(Choice::Send));
        }
    }

    #[test]
    fn change_and_return_never_restores_the_target() {
        let mut s = Session::default();
        s.begin(true, true);
        s.observe(false);
        s.observe(true);
        s.stop(Choice::Send);
        assert_eq!(s.recognized(), Some(Choice::Save));
        s.begin(false, false);
        s.stop(Choice::Review);
        s.recognized();
        assert_eq!(s.accept(Choice::Send), Some(Choice::Save));
    }

    #[test]
    fn unsupported_multiline_requests_review_instead_of_enter() {
        for choice in [Choice::Paste, Choice::Send, Choice::Review, Choice::Copy] {
            let mut s = Session::default();
            s.begin(true, true);
            s.stop(choice);
            s.require_copy();
            if choice == Choice::Copy {
                assert_eq!(s.recognized(), Some(Choice::Copy));
            } else {
                assert_eq!(s.recognized(), None);
                assert_eq!(s.stage, Stage::Review);
                assert!(!s.can_insert);
                assert_eq!(s.accept(Choice::Copy), Some(Choice::Copy));
            }
        }
    }

    #[test]
    fn stale_and_cancelled_results_do_not_commit() {
        let mut s = Session::default();
        s.begin(true, true);
        let old = s.id;
        s.stop(Choice::Send);
        s.cancel();
        assert_eq!(s.recognized(), None);
        s.begin(true, true);
        assert!(!s.preview_for(old));
        assert!(s.preview_for(s.id));
        s.stop(Choice::Review);
        assert!(!s.preview_for(s.id));
        s.recognized();
        s.cancel();
        assert_eq!(s.accept(Choice::Paste), None);
    }
}
