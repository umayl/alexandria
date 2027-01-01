use crate::library_gen::SHELVES;
use std::fs;
use std::io::{self, ErrorKind};
use std::path::Path;

const START: &str = "<!-- library-index:start -->";
const END: &str = "<!-- library-index:end -->";
const PAGE_SIZE: usize = 100;

fn invalid(message: impl Into<String>) -> io::Error {
    io::Error::new(ErrorKind::InvalidData, message.into())
}

fn seed_from_title(text: &str) -> io::Result<Vec<u16>> {
    let title = text.lines().next().unwrap_or("");
    let seed = title
        .strip_prefix("# Book `[")
        .and_then(|s| s.strip_suffix("]`"))
        .ok_or_else(|| invalid(format!("invalid Book title: {title}")))?;
    if seed.is_empty() {
        return Err(invalid("empty Book seed"));
    }
    seed.split(", ")
        .map(|value| {
            value
                .parse::<u16>()
                .map_err(|_| invalid(format!("invalid glyph in Book title: {title}")))
        })
        .collect()
}

fn replace_index(readme: &str, index: &str) -> io::Result<String> {
    if readme.matches(START).count() != 1 || readme.matches(END).count() != 1 {
        return Err(invalid(
            "README must contain exactly one pair of library index markers",
        ));
    }
    let start = readme.find(START).unwrap() + START.len();
    let end = readme.find(END).unwrap();
    if start > end {
        return Err(invalid("README library index markers are out of order"));
    }
    Ok(format!(
        "{}\n{}\n{}",
        &readme[..start],
        index,
        &readme[end..]
    ))
}

fn index() -> io::Result<String> {
    let root = Path::new("library").join("wing_1d_scroll");
    let mut shelves = Vec::new();
    for (directory, title) in SHELVES {
        let path = root.join(directory);
        let entries = match fs::read_dir(&path) {
            Ok(entries) => entries,
            // Git does not preserve the library generator's empty shelf directories.
            Err(error) if error.kind() == ErrorKind::NotFound => continue,
            Err(error) => return Err(error),
        };
        let mut books = Vec::new();
        for entry in entries {
            let entry = entry?;
            if !entry.file_type()?.is_file() {
                continue;
            }
            let name = entry
                .file_name()
                .into_string()
                .map_err(|_| invalid("non-UTF-8 library filename"))?;
            if !name.starts_with("book_") || !name.ends_with(".md") {
                continue;
            }
            let text = fs::read_to_string(entry.path())?;
            let seed = seed_from_title(&text)
                .map_err(|e| invalid(format!("{}: {e}", entry.path().display())))?;
            books.push((seed, name));
        }
        books.sort();
        if !books.is_empty() {
            shelves.push((directory, title, books));
        }
    }
    if shelves.is_empty() {
        return Err(invalid("no Scroll Book files found"));
    }
    let count: usize = shelves.iter().map(|(_, _, books)| books.len()).sum();
    let mut out = format!(
        "<details>\n<summary>Wing I · {count} Scrolls</summary>\n\nSeeds are ordered numerically within each shelf.\n\n"
    );
    for (directory, title, books) in shelves {
        let title = title
            .replace('&', "&amp;")
            .replace('<', "&lt;")
            .replace('>', "&gt;");
        let noun = if books.len() == 1 { "book" } else { "books" };
        out.push_str(&format!(
            "<details>\n<summary>{title} · {} {noun}</summary>\n\n",
            books.len()
        ));
        let paginate = books.len() > PAGE_SIZE;
        for (page, group) in books.chunks(PAGE_SIZE).enumerate() {
            if paginate {
                let first = page * PAGE_SIZE + 1;
                let last = first + group.len() - 1;
                out.push_str(&format!(
                    "<details>\n<summary>Books {first}–{last} · {:?} to {:?}</summary>\n\n",
                    group.first().unwrap().0,
                    group.last().unwrap().0
                ));
            }
            for line in group.chunks(8) {
                let links: Vec<String> = line
                    .iter()
                    .map(|(seed, name)| {
                        format!("[`{:?}`](library/wing_1d_scroll/{directory}/{name})", seed)
                    })
                    .collect();
                out.push_str(&links.join(" · "));
                out.push_str("\n\n");
            }
            if paginate {
                out.push_str("</details>\n\n");
            }
        }
        out.push_str("</details>\n\n");
    }
    out.push_str("</details>\n\n");
    out.push_str("[Wing II · Folio catalog](library/wing_2d_folio/TOP_FOLIOS.md) · ");
    out.push_str("[Wing III · Codex catalog](library/wing_3d_codex/TOP_CODICES.md)\n");
    Ok(out)
}

pub fn update(check: bool) -> io::Result<()> {
    let original = fs::read_to_string("README.md")?;
    let updated = replace_index(&original, &index()?)?;
    if check && original != updated {
        return Err(invalid("out of date; run `cargo run -- readme-index`"));
    }
    if !check && original != updated {
        fs::write("README.md", updated)?;
        println!("Updated the README library index.");
    } else {
        println!("README library index is current.");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn titles_preserve_long_seeds_and_reject_invalid_entries() {
        assert_eq!(
            seed_from_title("# Book `[0, 377, 1149, 1014, 8, 9, 12]`\n").unwrap(),
            vec![0, 377, 1149, 1014, 8, 9, 12]
        );
        assert!(seed_from_title("# Book `[0, nope]`").is_err());
        assert!(seed_from_title("# Book `[]`").is_err());
    }

    #[test]
    fn replacement_preserves_surrounding_text_and_requires_unique_markers() {
        let readme = format!("before\n{START}\nold\n{END}\nafter\n");
        let updated = replace_index(&readme, "new").unwrap();
        assert_eq!(updated, format!("before\n{START}\nnew\n{END}\nafter\n"));
        assert!(replace_index(&format!("{START}\n{START}\n{END}"), "new").is_err());
        assert!(replace_index(&format!("{END}\n{START}"), "new").is_err());
    }
}
