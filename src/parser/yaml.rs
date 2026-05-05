use std::error::Error;
use tree_sitter::{Node, Query, QueryCursor, StreamingIterator};
use tree_sitter_yaml::LANGUAGE;

use super::utils;

#[derive(Debug)]
enum NodeValue<'a> {
    String(&'a str),
    Integer(i32),
    Float(f32),
    Boolean(bool),
    Array(Vec<NodeValue<'a>>),
}

#[derive(Debug)]
pub struct NoteMetadata<'a> {
    id: Option<NodeValue<'a>>,
    tags: Option<NodeValue<'a>>,
}

fn get_flow_node_value<'a, 'b>(content: &'a [u8], node: &'b Node<'b>) -> Option<NodeValue<'a>> {
    if node.kind() != "flow_node" {
        return None;
    }
    let node = node.child(0)?.child(0)?;
    let value = utils::get_text(content, node.start_byte(), node.end_byte())?;

    let value = match node.kind() {
        "string_scalar" => NodeValue::String(value),
        "integer_scalar" => NodeValue::Integer(value.parse::<i32>().ok()?),
        "float_scalar" => NodeValue::Float(value.parse::<f32>().ok()?),
        "boolean_scalar" => NodeValue::Boolean(value.parse::<bool>().ok()?),
        _ => return None,
    };
    Some(value)
}

fn get_block_node_value<'a, 'b>(content: &'a [u8], node: &'b Node<'b>) -> Option<NodeValue<'a>> {
    if node.kind() != "block_node" {
        return None;
    }
    let root = node.child(0)?;
    let res = NodeValue::Array(
        root.named_children(&mut root.walk())
            .filter_map(|x| {
                let res = get_node_value(content, &x.named_child(0)?);
                println!("{res:?}, {:?}", &x.named_child(0));
                res
            })
            .collect(),
    );
    Some(res)
}

fn get_node_value<'a, 'b>(content: &'a [u8], node: &'b Node<'b>) -> Option<NodeValue<'a>> {
    match node.kind() {
        "flow_node" => get_flow_node_value(content, node),
        "block_node" => get_block_node_value(content, node),
        _ => None,
    }
}

pub fn parse<'a>(content: &'a [u8]) -> Result<NoteMetadata<'a>, Box<dyn Error>> {
    let mut res = NoteMetadata {
        id: None,
        tags: None,
    };

    let mut parser = utils::get_parser("yml")?;
    let tree = parser.parse(content, None).ok_or("haiz")?;
    let query_str = "
            (block_mapping_pair 
                key: (flow_node) @key 
                value: [
                    (flow_node)
                    (block_node (block_sequence (block_sequence_item (flow_node))))
                ] @value)
            ";
    let query = Query::new(&LANGUAGE.into(), query_str).unwrap();
    let mut query_cursor = QueryCursor::new();

    query_cursor
        .matches(&query, tree.root_node(), content)
        .filter_map(|m| {
            let key = m.captures.first()?;
            let value = m.captures.last()?;

            let key = utils::get_text(content, key.node.start_byte(), key.node.end_byte())?;

            Some((key, value.node))
        })
        .for_each(|(key, value)| match *key {
            "id" => res.id = get_node_value(content, value),
            "tags" => res.tags = get_node_value(content, value),
            _ => (),
        });

    Ok(res)
}
