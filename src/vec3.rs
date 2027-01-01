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

    #[must_use]
    pub fn components(self) -> [f32; 3] {
        self.0
    }
}
