pub struct MaterialComponent {
    pub material_id: u32,
}

impl crate::Component for MaterialComponent {
    fn default() -> Self {
        Self { material_id: 0 }
    }

    fn type_of() -> &'static str {
        "Material"
    }
}
