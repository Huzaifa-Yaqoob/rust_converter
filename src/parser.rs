use serde::{Deserialize, Serialize}; // Added Serialize
use pulldown_cmark::{html, Options, Parser};

#[derive(Deserialize, Serialize, Debug)]
pub struct Frontmatter {
    pub title: Option<String>,
    pub date: Option<String>,
}

#[derive(Serialize, Debug)] // This will be converted to JSON
pub struct ProcessedDocument {
    pub metadata: Option<Frontmatter>,
    pub html: String,
}

pub fn process_markdown(input: &str) -> ProcessedDocument {
    let mut options = Options::empty();
    options.insert(Options::ENABLE_TABLES);
    options.insert(Options::ENABLE_FOOTNOTES);

    // Split the content by '---'
    let parts: Vec<&str> = input.splitn(3, "---").collect();

    let (frontmatter, markdown_content) = if parts.len() == 3 {
        let yaml_str = parts[1];
        let md_str = parts[2];
        let meta: Option<Frontmatter> = serde_yaml::from_str(yaml_str).ok();
        (meta, md_str)
    } else {
        (None, input)
    };

    // Convert Markdown to HTML
    let parser = Parser::new_ext(markdown_content, options);
    let mut html_output = String::new();
    html::push_html(&mut html_output, parser);

    ProcessedDocument {
        metadata: frontmatter,
        html: html_output,
    }
}