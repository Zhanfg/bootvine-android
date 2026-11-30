//! Observations are distinct from confirmed completion.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State { Unknown, Stopped, Starting, Running, Restarting, Completed }
pub fn service_state(value: &str) -> State {
    match value {
        "stopped" => State::Stopped,
        "starting" => State::Starting,
        "running" => State::Running,
        "restarting" => State::Restarting,
        _ => State::Unknown,
    }
}
pub fn boot_completed(value: &str) -> State {
    if value == "1" { State::Completed } else { State::Unknown }
}
#[derive(Debug, Default)]
pub struct Timeline { first_running_ms: Option<u64>, last_ms: Option<u64> }
impl Timeline {
    /// Reject out-of-order observations; no inferred service start timestamp.
    pub fn observe(&mut self, at_ms: u64, state: State) -> bool {
        if self.last_ms.is_some_and(|last| at_ms < last) { return false; }
        self.last_ms = Some(at_ms);
        if state == State::Running && self.first_running_ms.is_none() {
            self.first_running_ms = Some(at_ms);
        }
        true
    }
    pub fn first_observed_running_ms(&self) -> Option<u64> { self.first_running_ms }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn unknown_is_not_success() { assert_eq!(service_state(""), State::Unknown); assert_eq!(boot_completed("0"), State::Unknown); }
    #[test] fn running_is_not_completed() { assert_eq!(service_state("running"), State::Running); assert_eq!(boot_completed("1"), State::Completed); }
    #[test] fn first_observation_stable() { let mut t=Timeline::default(); assert!(t.observe(10, State::Running)); assert!(!t.observe(9, State::Stopped)); assert!(t.observe(20, State::Running)); assert_eq!(t.first_observed_running_ms(), Some(10)); }
}
