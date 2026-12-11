pub struct TransformComponent {
    pub position: aerin_math::Vec3,
    pub rotation: aerin_math::Vec3,
    pub scale: aerin_math::Vec3,
}

impl crate::Component for TransformComponent {
    fn default() -> Self {
        Self {
            position: aerin_math::Vec3::ZERO,
            rotation: aerin_math::Vec3::ZERO,
            scale: aerin_math::Vec3::ONE,
        }
    }

    fn type_of() -> &'static str {
        "Transform"
    }
}
