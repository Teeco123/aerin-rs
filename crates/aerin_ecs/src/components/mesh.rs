pub struct MeshComponent {
    pub mesh_id: u32,
}

impl crate::Component for MeshComponent {
    fn default() -> Self {
        Self { mesh_id: 0 }
    }

    fn type_of() -> &'static str {
        "Mesh"
    }
}
