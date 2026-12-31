use crate::Vec3;

/// An anchor expressed in the local coordinates of one surface.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Contact {
    pub surface: u32,
    pub local_point: Vec3,
    local_normal: Vec3,
}

impl Contact {
    /// Rejects a zero normal. The original magnitude is preserved.
    #[must_use]
    pub fn new(surface: u32, local_point: Vec3, local_normal: Vec3) -> Option<Self> {
        local_normal
            .components()
            .into_iter()
            .any(|axis| axis != 0.0)
            .then_some(Self {
                surface,
                local_point,
                local_normal,
            })
    }

    #[must_use]
    pub fn local_normal(self) -> Vec3 {
        self.local_normal
    }
}
