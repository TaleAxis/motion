use crate::{Contact, Vec3};

/// Joint positions in scene coordinates, ordered from attachment to tip.
#[derive(Debug, PartialEq)]
pub struct ChainPose {
    pub joints: Vec<Vec3>,
    /// A free tip has no anchor.
    pub contact: Option<Contact>,
}
