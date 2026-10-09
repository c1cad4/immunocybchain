//! Replay bookkeeping for already authenticated messages. Transport authentication
//! remains the responsibility of Noise/CybChat; this is not a consensus chain.
use std::collections::{HashSet, VecDeque};

pub fn validate_message_identity(id: &str, sender: &str) -> Result<(), String> {
    if id.trim().is_empty() || sender.trim().is_empty() {
        return Err("message identity or sender is empty".into());
    }
    if id.len() > 256 || sender.len() > 256 {
        return Err("message identity or sender exceeds 256 bytes".into());
    }
    Ok(())
}

pub struct ReplayWindow {
    capacity: usize,
    seen: HashSet<String>,
    order: VecDeque<String>,
}
impl ReplayWindow {
    pub fn new(capacity: usize) -> Result<Self, String> {
        if capacity == 0 {
            return Err("replay window capacity must be positive".into());
        }
        Ok(Self {
            capacity,
            seen: HashSet::new(),
            order: VecDeque::new(),
        })
    }
    /// Returns false for a replay. Use durable persistence for restarts or a
    /// threat model that needs protection beyond this bounded session window.
    pub fn claim(&mut self, id: &str, sender: &str) -> Result<bool, String> {
        validate_message_identity(id, sender)?;
        if self.seen.contains(id) {
            return Ok(false);
        }
        if self.order.len() == self.capacity {
            self.seen.remove(&self.order.pop_front().unwrap());
        }
        self.seen.insert(id.into());
        self.order.push_back(id.into());
        Ok(true)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn replay_and_capacity() {
        let mut window = ReplayWindow::new(2).unwrap();
        assert!(window.claim("one", "peer").unwrap());
        assert!(!window.claim("one", "other-peer").unwrap());
        assert!(window.claim("two", "peer").unwrap());
        assert!(window.claim("three", "peer").unwrap());
        assert!(!window.claim("three", "peer").unwrap());
        assert!(window.claim("one", "peer").unwrap());
    }
    #[test]
    fn invalid_identity_is_not_stored() {
        assert!(ReplayWindow::new(0).is_err());
        let mut window = ReplayWindow::new(1).unwrap();
        assert!(window.claim("", "peer").is_err());
        assert!(window.claim("id", &"x".repeat(257)).is_err());
        assert!(window.claim("id", "peer").unwrap());
    }
}
