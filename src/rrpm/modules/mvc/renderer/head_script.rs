use crate::rrpm::modules::mvc::renderer::template;

//These each need to be structs & I'm thinking some Tag interface that defines add property & etc
//For now use strings & enum to pass in add_tag
pub enum HeadScriptTag {
    Title,
    Base,
    Link,
    Meta,
    Script,
    Style
}
pub struct HeadScript {
    pub template_name: &'static str,
    pub head_tags: Vec<String>
}
/* Headscript might need to change with the &'static str if I want a HeadScript Js var store */
impl HeadScript {
    pub fn new() -> HeadScript {
        return HeadScript {
            template_name: "HeadScript",
            head_tags: vec![]
        };
    }

    pub fn add_tag(&mut self, tag_type: HeadScriptTag, data: Vec<(&str, &str)>, content: &str) {
        let mut properties = String::from("");
        for (property, value) in data {
            properties = properties + " " + property + "='" + value + "'";
        }
        match tag_type {
            HeadScriptTag::Title => self.head_tags.push("<title ".to_owned() + &properties + ">" + content + "</title>"),
            HeadScriptTag::Base => self.head_tags.push("<base ".to_owned() + &properties + ">"),
            HeadScriptTag::Link => self.head_tags.push("<link ".to_owned() + &properties + ">"),
            HeadScriptTag::Meta => self.head_tags.push("<meta ".to_owned() + &properties + ">"),
            HeadScriptTag::Script => self.head_tags.push("<script ".to_owned() + &properties + ">" + content + "</script>"),
            HeadScriptTag::Style => self.head_tags.push("<style ".to_owned() + &properties + ">" + content + "</style>")
        }
    }

    pub fn add_tag_dynamic(&mut self, tag_type: HeadScriptTag, data: Vec<(String, String)>, content: String) {
        let mut properties = String::from("");
        for (property, value) in data {
            properties = properties + " " + &property + "='" + &value + "'";
        }
        match tag_type {
            HeadScriptTag::Title => self.head_tags.push("<title ".to_owned() + &properties + ">" + &content + "</title>"),
            HeadScriptTag::Base => self.head_tags.push("<base ".to_owned() + &properties + ">"),
            HeadScriptTag::Link => self.head_tags.push("<link ".to_owned() + &properties + ">"),
            HeadScriptTag::Meta => self.head_tags.push("<meta ".to_owned() + &properties + ">"),
            HeadScriptTag::Script => self.head_tags.push("<script ".to_owned() + &properties + ">" + &content + "</script>"),
            HeadScriptTag::Style => self.head_tags.push("<style ".to_owned() + &properties + ">" + &content + "</style>")
        }
    }
}
impl template::Template for HeadScript {
    fn get_name(&self) -> &str {
        return self.template_name;
    }

    fn render(&mut self) -> Result<Vec<u8>, (axum::http::StatusCode, String)> {
        let mut response: Vec<u8> = vec![];
        response.append(&mut b"<head>".to_vec());
        for tag in self.head_tags.iter_mut() {
            response.append(&mut tag.as_bytes().to_vec()); //Copies, into_bytes cannot move mutable reference
        }
        response.append(&mut b"</head>".to_vec());
        return Ok(response);
    }
}
