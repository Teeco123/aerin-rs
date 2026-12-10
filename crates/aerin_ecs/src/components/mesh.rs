pub struct Mesh {
    pub mesh: Option<aerin_renderer::Mesh>,
}

impl crate::Component for Mesh {
    fn default() -> Self {
        Self { mesh: None }
    }

    fn type_of() -> &'static str {
        "Mesh"
    }
}
