use tree_sitter::{Language, Parser};

pub fn get_text<'a>(content: &'a [u8], start: usize, end: usize) -> Option<&'a str> {
    str::from_utf8(&content[start..end]).ok()
}

pub fn get_parser(ext: &str) -> Result<Parser, &str> {
    let mut parser = Parser::new();

    let lang: &Language = match ext {
        "md" => &tree_sitter_md::LANGUAGE.into(),
        "yml" => &tree_sitter_yaml::LANGUAGE.into(),
        _ => return Err("haiz"),
    };

    parser.set_language(lang).expect("Error loading grammar");

    Ok(parser)
}
