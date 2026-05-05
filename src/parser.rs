use std::error::Error;

use crate::parser::yaml::NoteMetadata;

mod utils;

pub mod markdown;
pub mod yaml;

pub fn parse<'a, 'b>(
    content: &'a [u8],
    extension: &'b str,
) -> Result<NoteMetadata<'a>, Box<dyn Error>> {
    match extension {
        "md" => markdown::parse(&content),
        "yml" => yaml::parse(&content),
        _ => Err("haiz".into()),
    }
}
