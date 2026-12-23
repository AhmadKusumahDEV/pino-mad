use std::time::{Duration, Instant};

pub const AUTOSAVE_DEBOUNCE: Duration = Duration::from_millis(500);
pub const AUTOSAVE_RETRY_DELAY: Duration = Duration::from_millis(500);

#[derive(Clone, Debug)]
pub struct AutoSave {
    dirty: bool,
    due_at: Option<Instant>,
    retry_at: Option<Instant>,
}

impl Default for AutoSave {
    fn default() -> Self {
        Self::new()
    }
}

impl AutoSave {
    pub fn new() -> Self {
        Self {
            dirty: false,
            due_at: None,
            retry_at: None,
        }
    }

    pub fn notify_change(&mut self, now: Instant) {
        self.dirty = true;
        self.due_at = Some(now + AUTOSAVE_DEBOUNCE);
    }

    pub fn is_dirty(&self) -> bool {
        self.dirty
    }

    pub fn should_save(&self, now: Instant) -> bool {
        if !self.dirty {
            return false;
        }
        let debounce_elapsed = self.due_at.is_none_or(|due| now >= due);
        let retry_elapsed = self.retry_at.is_none_or(|retry| now >= retry);
        debounce_elapsed && retry_elapsed
    }

    pub fn mark_saved(&mut self) {
        self.dirty = false;
        self.due_at = None;
        self.retry_at = None;
    }

    pub fn mark_save_failed(&mut self, now: Instant) {
        self.retry_at = Some(now + AUTOSAVE_RETRY_DELAY);
    }

    pub fn wants_flush(&self) -> bool {
        self.dirty
    }
}
