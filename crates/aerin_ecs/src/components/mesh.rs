pub struct MeshComponent {
    pub mesh_id: Option<u32>,
}

impl crate::Component for MeshComponent {
    fn default() -> Self {
        Self { mesh_id: None }
    }

    fn type_of() -> &'static str {
        "Mesh"
    }
}
