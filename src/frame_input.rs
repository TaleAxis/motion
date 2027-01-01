use std::time::Duration;

use crate::{Contact, Vec3};

/// Visible inputs supplied by a client adapter for one display frame.
#[derive(Debug)]
pub struct FrameInput<'a> {
    /// Desired body position in scene coordinates.
    pub body_target: Vec3,
    pub candidates: &'a [Contact],
    /// One entry per chain, in the same order as the model profile.
    pub previous_contacts: &'a [Option<Contact>],
    /// Elapsed presentation time, independent of the game clock.
    pub elapsed: Duration,
}
