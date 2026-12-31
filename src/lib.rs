#![forbid(unsafe_code)]
//! Client-side pose data. The host owns game state and scene transforms.

use std::time::Duration;

/// A finite position or direction with coordinates in XYZ order.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Vec3([f32; 3]);

impl Vec3 {
    /// Returns None if any component is NaN or infinite.
    pub fn new(components: [f32; 3]) -> Option<Self> {
        components
            .into_iter()
            .all(f32::is_finite)
            .then_some(Self(components))
    }

    pub fn components(self) -> [f32; 3] {
        self.0
    }
}

/// An anchor expressed in the local coordinates of one surface.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Contact {
    pub surface: u32,
    pub local_point: Vec3,
    local_normal: Vec3,
}

impl Contact {
    /// Rejects a zero normal. The original magnitude is preserved.
    pub fn new(surface: u32, local_point: Vec3, local_normal: Vec3) -> Option<Self> {
        (local_normal.components() != [0.; 3]).then_some(Self {
            surface,
            local_point,
            local_normal,
        })
    }

    pub fn local_normal(self) -> Vec3 {
        self.local_normal
    }
}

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

/// Joint positions in scene coordinates, ordered from attachment to tip.
#[derive(Debug, PartialEq)]
pub struct ChainPose {
    pub joints: Vec<Vec3>,
    /// A free tip has no anchor.
    pub contact: Option<Contact>,
}

/// Client-side body position and chains in model order.
#[derive(Debug, PartialEq)]
pub struct Pose {
    pub body: Vec3,
    pub chains: Vec<ChainPose>,
}
