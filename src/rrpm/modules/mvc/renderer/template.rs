use crate::rrpm::modules::mvc::renderer::renderer;
use crate::rrpm::modules::mvc::renderer::partial;

//Look to maybe traits, in concept a Component is a Template That can also be rendered
//I want to keep templates & their components synonymous in function except separate in concept
//I think Template should be the trait and the type that's epected by renderer
//

#[derive(PartialEq)]
pub enum TemplateData {
    TemplateData(serde_json::Value),
    None
}

/* Look to pass in HandleBars renderer into templates */ //Can't help but feel this is inverted to standards
pub trait Template {
    fn get_name(&self) -> &str;
    fn render(&mut self) -> Result<Vec<u8>, (axum::http::StatusCode, String)>; //Role with StatusCode (Might make error type)
    //If I can make a default implementation / helper for render that would be nice
}

pub struct PageTemplate<'a> {
    pub renderer: &'a mut dyn renderer::Renderer, /* Look To Replace This With RC Dyn For Ease Of Use */
    pub template_name: &'static str,
    pub template_path: String,
    pub template_data: TemplateData,
    pub partial_templates: Vec<partial::Partial<'a>>,
}
impl<'a> PageTemplate<'a> {
    pub fn new(renderer: &'a mut dyn renderer::Renderer, template_name: &'static str, file_name: &'static str, template_data: TemplateData) -> PageTemplate<'a> {
        let template_dir = String::from("./src/view/pages/");
        return PageTemplate {
            renderer: renderer,
            template_name: template_name,
            template_path: template_dir + file_name,
            template_data: template_data,
            partial_templates: vec![],
        };
    }

    //Doesn't handle null, I'm hoping more efficient, null should be impossible with serde generated JSON values
    pub fn merge_json(a: &mut serde_json::Value, b: serde_json::Value) {
        match (a, b) {
            (a @ &mut serde_json::Value::Object(_), serde_json::Value::Object(b)) => {
                let a = a.as_object_mut().unwrap();
                for (k, v) in b {
                    PageTemplate::merge_json(a.entry(k).or_insert(serde_json::Value::Null), v);
                }
            }
            (a, b) => *a = b,
        };
    }

    pub fn add_data(&mut self, template_data: TemplateData) {
        if self.template_data == TemplateData::None {
            self.template_data = template_data;
        } else if let TemplateData::TemplateData(owned_data) = &mut self.template_data {
            if let TemplateData::TemplateData(data) = template_data {
                PageTemplate::merge_json(owned_data, data);
            }
        }
    }

    pub fn add_partial(&mut self, template: partial::Partial<'a>) {
        self.partial_templates.push(template);
    }

    pub fn render(&mut self) -> Result<Vec<u8>, (axum::http::StatusCode, String)> {
        <Self as Template>::render(self)
    }
}
impl Template for PageTemplate<'_> {
    fn get_name(&self) -> &str {
        return self.template_name;
    }

    fn render(&mut self) -> Result<Vec<u8>, (axum::http::StatusCode, String)> {
        for i in 0..self.partial_templates.len() {
            let partial = &mut self.partial_templates[i];
            let partial_name = partial.get_name().to_owned();
            let res = match partial.render() {
                Ok(res) =>  res,
                Err(err) => return Err(err),
            };
            match String::from_utf8(res) {
                Ok(res) => self.add_data(TemplateData::TemplateData(serde_json::json!({ (partial_name): res }))),
                Err(err) => return Err((axum::http::StatusCode::INTERNAL_SERVER_ERROR, format!("Utf8 read error: {}", err))),
            };
        }

        let template_data = match &self.template_data {
            TemplateData::TemplateData(data) => Some(data),
            TemplateData::None => None,
        };
        return self.renderer.render(self.template_name, self.template_path.as_str(), &template_data.unwrap());
    }
}

pub struct LambdaTemplate<'a> {
    pub renderer: &'a mut dyn renderer::Renderer, /* Look To Replace This With RC Dyn For Ease Of Use */
    pub template_source: String,
    pub template_data: TemplateData,
    pub partial_templates: Vec<partial::Partial<'a>>,
}
impl<'a> LambdaTemplate<'a> {
    pub fn new(renderer: &'a mut dyn renderer::Renderer, template_source: String, template_data: TemplateData) -> LambdaTemplate<'a> {
        return LambdaTemplate {
            renderer: renderer,
            template_source: template_source,
            template_data: template_data,
            partial_templates: vec![],
        };
    }

    //Doesn't handle null, I'm hoping more efficient, null should be impossible with serde generated JSON values
    pub fn merge_json(a: &mut serde_json::Value, b: serde_json::Value) {
        match (a, b) {
            (a @ &mut serde_json::Value::Object(_), serde_json::Value::Object(b)) => {
                let a = a.as_object_mut().unwrap();
                for (k, v) in b {
                    LambdaTemplate::merge_json(a.entry(k).or_insert(serde_json::Value::Null), v);
                }
            }
            (a, b) => *a = b,
        };
    }

    pub fn add_data(&mut self, template_data: TemplateData) {
        if self.template_data == TemplateData::None {
            self.template_data = template_data;
        } else if let TemplateData::TemplateData(owned_data) = &mut self.template_data {
            if let TemplateData::TemplateData(data) = template_data {
                LambdaTemplate::merge_json(owned_data, data);
            }
        }
    }

    pub fn add_partial(&mut self, template: partial::Partial<'a>) {
        self.partial_templates.push(template);
    }

    pub fn render(&mut self) -> Result<Vec<u8>, (axum::http::StatusCode, String)> {
        <Self as Template>::render(self)
    }
}
impl Template for LambdaTemplate<'_> {
    fn get_name(&self) -> &str {
        return "N/A";
    }

    fn render(&mut self) -> Result<Vec<u8>, (axum::http::StatusCode, String)> {
        for i in 0..self.partial_templates.len() {
            let partial = &mut self.partial_templates[i];
            let partial_name = partial.get_name().to_owned();
            let res = match partial.render() {
                Ok(res) =>  res,
                Err(err) => return Err(err),
            };
            match String::from_utf8(res) {
                Ok(res) => self.add_data(TemplateData::TemplateData(serde_json::json!({ (partial_name): res }))),
                Err(err) => return Err((axum::http::StatusCode::INTERNAL_SERVER_ERROR, format!("Utf8 read error: {}", err))),
            };
        }

        let template_data = match &self.template_data {
            TemplateData::TemplateData(data) => Some(data),
            TemplateData::None => None,
        };
        return self.renderer.render_from_string(self.template_source.as_str(), &template_data.unwrap());
    }
}
