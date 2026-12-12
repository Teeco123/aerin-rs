pub struct ShaderComponent {
    pub shader_id: u32,
}

impl crate::Component for ShaderComponent {
    fn default() -> Self {
        Self { shader_id: 0 }
    }

    fn type_of() -> &'static str {
        "Shader"
    }
}
