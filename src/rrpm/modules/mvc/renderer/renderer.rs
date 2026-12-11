pub trait Renderer { /* This Should Be &str's Up Through Page Templates */
    fn render(&mut self, template_name: &str, template_path: &str, data: &serde_json::Value) -> Result<Vec<u8>, (axum::http::StatusCode, String)>;
    fn render_from_string(&mut self, template_source: &str, data: &serde_json::Value) -> Result<Vec<u8>, (axum::http::StatusCode, String)>;
}
