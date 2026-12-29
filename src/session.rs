#[derive(Default)]
pub struct Session {
    generation: u64,
    busy: bool,
}
impl Session {
    pub fn begin(&mut self) -> Option<u64> {
        if self.busy {
            return None;
        }
        self.busy = true;
        self.generation += 1;
        Some(self.generation)
    }
    pub fn active(&self, id: u64) -> bool {
        self.busy && self.generation == id
    }
    pub fn cancel(&mut self) {
        self.busy = false;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn canceled_capture_cannot_reopen_on_late_completion() {
        let mut session = Session::default();
        let old = session.begin().unwrap();
        assert!(session.begin().is_none());
        session.cancel();
        assert!(!session.active(old));
        let next = session.begin().unwrap();
        assert!(session.active(next));
        assert!(!session.active(old));
    }
}
