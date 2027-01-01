use crate::{ChainPose, Vec3};

/// Client-side body position and chains in model order.
#[derive(Debug, PartialEq)]
pub struct Pose {
    pub body: Vec3,
    pub chains: Vec<ChainPose>,
}
