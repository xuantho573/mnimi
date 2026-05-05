use core::error;
use std::{
    fs, io,
    path::{Path, PathBuf},
};

mod parser;

fn main() -> Result<(), Box<dyn error::Error>> {
    let path = Path::new(".");
    let mut res = Vec::new();
    let _ = list_files(
        path,
        &mut res,
        &ListFileOption {
            exclude: Some(vec!["./target", "./.git"]),
            extensions: Some(vec!["md"]),
        },
    );
    for path in res {
        let content = fs::read(&path)?;
        parser::parse(
            &content,
            path.extension().ok_or("haiz")?.to_str().ok_or("haiz")?,
        )?;
    }
    Ok(())
}

struct ListFileOption<'a> {
    exclude: Option<Vec<&'a str>>,
    extensions: Option<Vec<&'a str>>,
}

impl<'a> Default for ListFileOption<'a> {
    fn default() -> Self {
        ListFileOption {
            exclude: None,
            extensions: None,
        }
    }
}

fn list_files(path: &Path, res: &mut Vec<PathBuf>, options: &ListFileOption) -> io::Result<()> {
    fs::read_dir(path)?
        .map(|res| res.map(|e| e.path()))
        .filter_map(|x| x.ok())
        .filter_map(|entry| {
            if options
                .exclude
                .as_ref()
                .is_some_and(|e| e.iter().any(|p| entry.starts_with(p)))
            {
                None
            } else {
                Some(entry)
            }
        })
        .for_each(|entry| {
            if entry.is_file()
                && entry.extension().is_some_and(|ext| {
                    options
                        .extensions
                        .as_ref()
                        .is_none_or(|x| x.contains(&ext.to_str().unwrap_or("")))
                })
            {
                res.push(entry);
            } else if entry.is_dir() {
                list_files(&entry, res, options);
            }
        });

    Ok(())
}
