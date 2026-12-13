//! IRQ gated polling state machine.
//!
//! The CST816D raises IRQ for every report it wants the host to read, including
//! releases. The firmware polls on a timer and only hits the I2C bus when IRQ is
//! asserted, which is what keeps a shared 400 kHz bus quiet.
//!
//! The state machine is bus-free so it can be driven by host tests: an asserted
//! IRQ opens one read window (`Idle` -> `AwaitingReport`), a failed read reopens
//! it on the next poll (`Backoff`), and a successful read closes it.
//!
//! A released report (`finger_count == 0`) also proves nothing is held, so a
//! stuck-low IRQ with no coordinates must not be treated as a phantom contact.
//! The front panel hit-tests release reports away, and the state machine tracks
//! contact transitions so callers can act on the press edge only.

use crate::logic::TouchSnapshot;

/// What the caller should do after offering an IRQ level to the state machine.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Poll {
    /// IRQ is released: nothing to do.
    Idle,
    /// IRQ is asserted: read the touch header and feed it to [`TouchState::report`].
    Read,
}

/// Coarse phase of the polling loop.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Phase {
    /// Waiting for the next touch or gesture.
    #[default]
    Idle,
    /// A read is pending for the asserted IRQ.
    AwaitingReport,
    /// A read failed; retry on the next poll.
    Backoff,
}

/// Contact state and IRQ bookkeeping for one touch controller.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct TouchState {
    phase: Phase,
    last: TouchSnapshot,
    contact: bool,
    failed_reads: u16,
}

impl TouchState {
    /// A fresh state machine with no recorded contact.
    pub const fn new() -> Self {
        Self {
            phase: Phase::Idle,
            last: TouchSnapshot::released(),
            contact: false,
            failed_reads: 0,
        }
    }

    /// Current phase.
    pub const fn phase(&self) -> Phase {
        self.phase
    }

    /// The last accepted report.
    pub const fn last(&self) -> TouchSnapshot {
        self.last
    }

    /// `true` while a finger is down.
    pub const fn is_contact(&self) -> bool {
        self.contact
    }

    /// Consecutive failed reads since the last success.
    pub const fn consecutive_failures(&self) -> u16 {
        self.failed_reads
    }

    /// Offer the current IRQ level (active low) to the state machine.
    ///
    /// Returns [`Poll::Read`] once per asserted-IRQ window; a repeat poll while
    /// the report is still unread returns [`Poll::Idle`] so the caller does not
    /// hammer the bus.
    pub fn poll(&mut self, irq_active: bool) -> Poll {
        if !irq_active {
            // IRQ released: any pending window is over, and a stuck low read no
            // longer blocks the next edge.
            self.phase = Phase::Idle;
            return Poll::Idle;
        }
        match self.phase {
            Phase::Idle | Phase::Backoff => {
                self.phase = Phase::AwaitingReport;
                Poll::Read
            }
            Phase::AwaitingReport => Poll::Idle,
        }
    }

    /// Record a successful bus read.
    ///
    /// Returns `Ok(true)` for a new contact edge, `Ok(false)` otherwise.
    pub fn report(&mut self, snapshot: TouchSnapshot) -> bool {
        let was = self.contact;
        self.contact = snapshot.has_contact();
        self.last = snapshot;
        self.failed_reads = 0;
        self.phase = Phase::Idle;
        !was && self.contact
    }

    /// Record a failed bus read.
    ///
    /// The pending window stays open so the next poll retries; the caller keeps
    /// the previous report and contact state so a transient error does not look
    /// like a release.
    pub fn read_failed(&mut self) {
        self.failed_reads = self.failed_reads.saturating_add(1);
        self.phase = Phase::Backoff;
    }

    /// Forget contact state after a controller reset or bus re-init.
    pub fn reset(&mut self) {
        *self = Self::new();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn contact(raw_x: u16, raw_y: u16) -> TouchSnapshot {
        TouchSnapshot {
            gesture_raw: 0,
            finger_count: 1,
            raw_x,
            raw_y,
        }
    }

    #[test]
    fn released_irq_never_triggers_a_read() {
        let mut state = TouchState::new();
        assert_eq!(state.poll(false), Poll::Idle);
        assert_eq!(state.phase(), Phase::Idle);
        assert_eq!(state.poll(true), Poll::Read);
        assert_eq!(state.poll(true), Poll::Idle);
        assert_eq!(state.poll(false), Poll::Idle);
        assert_eq!(state.poll(true), Poll::Read);
    }

    #[test]
    fn contact_edges_track_press_and_release() {
        let mut state = TouchState::new();
        assert!(state.report(contact(10, 20)));
        assert!(state.is_contact());
        assert!(!state.report(contact(11, 20)));
        assert!(state.is_contact());
        assert!(!state.report(TouchSnapshot::released()));
        assert!(!state.is_contact());
        assert!(state.report(contact(10, 20)));
    }

    #[test]
    fn failed_read_keeps_contact_and_retries() {
        let mut state = TouchState::new();
        state.report(contact(10, 20));
        assert_eq!(state.poll(true), Poll::Read);
        state.read_failed();
        assert_eq!(state.consecutive_failures(), 1);
        assert!(state.is_contact());
        assert_eq!(state.phase(), Phase::Backoff);
        assert_eq!(state.poll(true), Poll::Read);
        assert_eq!(state.poll(true), Poll::Idle);
        state.report(TouchSnapshot::released());
        assert_eq!(state.consecutive_failures(), 0);
        assert!(!state.is_contact());
    }

    #[test]
    fn reset_clears_contact_and_counters() {
        let mut state = TouchState::new();
        state.poll(true);
        state.read_failed();
        state.report(contact(1, 2));
        state.reset();
        assert_eq!(state, TouchState::new());
    }

    #[test]
    fn stuck_low_irq_cannot_synthesize_contact() {
        let mut state = TouchState::new();
        for _ in 0..8 {
            let _ = state.poll(true);
            state.report(TouchSnapshot::released());
        }
        assert!(!state.is_contact());
    }
}
