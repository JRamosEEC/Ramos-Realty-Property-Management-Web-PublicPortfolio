use crate::rrpm::modules::mvc::renderer::template;

pub struct InlineScript {
    pub template_name: &'static str,
    //tags: Vec<String>
}
impl InlineScript {
    pub fn new() -> InlineScript {
        return InlineScript {
            template_name: "InlineScript"
        };
    }
}
impl template::Template for InlineScript {
    fn get_name(&self) -> &str {
        return self.template_name;
    }

    fn render(&mut self) -> Result<Vec<u8>, (axum::http::StatusCode, String)> {
        return Ok(b"<script></script>".to_vec()); //Turn into struct, control tags as properties
    }
}
