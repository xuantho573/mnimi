use std::error::Error;

use crate::parser::{
    utils,
    yaml::{self, NoteMetadata},
};

pub fn parse<'a>(content: &'a [u8]) -> Result<NoteMetadata<'a>, Box<dyn Error>> {
    let tree = utils::get_parser("md")?
        .parse(&content, None)
        .ok_or("No tree")?;
    let frontmatter_node = tree.root_node().child(0).ok_or("No frontmatter")?;
    let yaml_code = &content[frontmatter_node.start_byte()..frontmatter_node.end_byte()];

    yaml::parse(&yaml_code)
}
