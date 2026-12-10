pub struct Camera {
    pub fov: f32,
    pub width: u32,
    pub height: u32,
    pub near_plane: f32,
    pub far_plane: f32,
}

impl crate::Component for Camera {
    fn default() -> Self {
        Self {
            fov: 90.0,
            width: 800,
            height: 800,
            near_plane: 0.1,
            far_plane: 200.0,
        }
    }
    fn type_of() -> &'static str {
        "Camera"
    }
}
