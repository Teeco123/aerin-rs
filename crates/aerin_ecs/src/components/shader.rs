pub struct ShaderComponent {
    pub shader_id: Option<u32>,
}

impl crate::Component for ShaderComponent {
    fn default() -> Self {
        Self { shader_id: None }
    }

    fn type_of() -> &'static str {
        "Shader"
    }
}
