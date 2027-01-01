use crate::library_gen::SHELVES;
use std::fs;
use std::io::{self, ErrorKind};
use std::path::Path;

const START: &str = "<details>\n<summary>Wing I ·";
const END: &str = "\n</details>\n\n## Contents";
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
            "README must contain exactly one library index and contents boundary",
        ));
    }
    let start = readme.find(START).unwrap();
    let end = readme.find(END).unwrap();
    if start > end {
        return Err(invalid("README library index boundaries are out of order"));
    }
    Ok(format!("{}{}{}", &readme[..start], index, &readme[end..]))
}

fn append_scroll_books(out: &mut String, directory: &str, books: &[(Vec<u16>, String)]) {
    out.push_str("| Seed | Seed |\n|---|---|\n");
    for row in books.chunks(2) {
        out.push('|');
        for (seed, name) in row {
            out.push_str(&format!(
                " [{seed:?}](library/wing_1d_scroll/{directory}/{name}) |"
            ));
        }
        for _ in row.len()..2 {
            out.push_str(" |");
        }
        out.push('\n');
    }
    out.push('\n');
}

fn append_hyper_catalog(
    out: &mut String,
    title: &str,
    path: &str,
    catalog: &str,
) -> io::Result<()> {
    let mut lines = catalog
        .lines()
        .skip_while(|line| !line.starts_with("| Seed Cube |"));
    let header = lines
        .next()
        .ok_or_else(|| invalid(format!("missing catalog table in {path}")))?;
    let separator = lines
        .next()
        .filter(|line| line.starts_with("|---"))
        .ok_or_else(|| invalid(format!("invalid catalog table in {path}")))?;
    let rows: Vec<_> = lines.take_while(|line| line.starts_with('|')).collect();
    if rows.is_empty() {
        return Err(invalid(format!("empty catalog table in {path}")));
    }
    out.push_str(&format!(
        "<details>\n<summary>{title} · {} sampled runs</summary>\n\n",
        rows.len()
    ));
    out.push_str(&format!("[Open the full catalog]({path})\n\n"));
    if catalog.contains("**Snapshot limitation:**") {
        out.push_str("This sample predates the correction to always-passing representatives.\n\n");
    }
    out.push_str("These entries are catalog rows, not individual Book pages.\n\n");
    for (page, group) in rows.chunks(50).enumerate() {
        let first = page * 50 + 1;
        let last = first + group.len() - 1;
        out.push_str(&format!(
            "<details>\n<summary>Runs {first}–{last}</summary>\n\n"
        ));
        out.push_str(header);
        out.push('\n');
        out.push_str(separator);
        out.push('\n');
        for row in group {
            out.push_str(row);
            out.push('\n');
        }
        out.push_str("\n</details>\n\n");
    }
    out.push_str("</details>\n\n");
    Ok(())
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
        for group in books.chunks(PAGE_SIZE) {
            if paginate {
                out.push_str(&format!(
                    "<details>\n<summary>Seeds {:?} to {:?}</summary>\n\n",
                    group.first().unwrap().0,
                    group.last().unwrap().0
                ));
            }
            append_scroll_books(&mut out, directory, group);
            if paginate {
                out.push_str("</details>\n\n");
            }
        }
        out.push_str("</details>\n\n");
    }
    out.push_str("</details>\n\n");
    append_hyper_catalog(
        &mut out,
        "Wing II · 2D Folios",
        "library/wing_2d_folio/TOP_FOLIOS.md",
        &fs::read_to_string("library/wing_2d_folio/TOP_FOLIOS.md")?,
    )?;
    append_hyper_catalog(
        &mut out,
        "Wing III · 3D Codices",
        "library/wing_3d_codex/TOP_CODICES.md",
        &fs::read_to_string("library/wing_3d_codex/TOP_CODICES.md")?,
    )?;
    Ok(out)
}

pub fn update(check: bool) -> io::Result<()> {
    let original = fs::read_to_string("README.md")?.replace("\r\n", "\n");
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
    fn replacement_preserves_surrounding_text_and_requires_unique_boundaries() {
        let readme = format!("before\n{START} old\n{END}\nafter\n");
        let new_index = format!("{START} new\n");
        let updated = replace_index(&readme, &new_index).unwrap();
        assert_eq!(updated, format!("before\n{START} new\n{END}\nafter\n"));
        assert!(replace_index(&format!("{START}\n{START}\n{END}"), &new_index).is_err());
        assert!(replace_index(&format!("{END}\n{START}"), &new_index).is_err());
    }

    #[test]
    fn scroll_books_use_aligned_rows_and_keep_the_final_partial_row() {
        let books = vec![
            (vec![1], "book_1.md".to_string()),
            (vec![2, 3], "book_2.md".to_string()),
            (vec![4], "book_4.md".to_string()),
        ];
        let mut output = String::new();
        append_scroll_books(&mut output, "shelf", &books);
        assert_eq!(
            output,
            "| Seed | Seed |\n|---|---|\n\
             | [[1]](library/wing_1d_scroll/shelf/book_1.md) | [[2, 3]](library/wing_1d_scroll/shelf/book_2.md) |\n\
             | [[4]](library/wing_1d_scroll/shelf/book_4.md) | |\n\n"
        );
    }

    #[test]
    fn hyper_catalog_pages_preserve_rows_and_snapshot_warning() {
        let rows: Vec<_> = (0..51).map(|i| format!("| `{i}` | value |")).collect();
        let table = format!("| Seed Cube | Preview |\n|---|---|\n{}\n", rows.join("\n"));
        let mut output = String::new();
        append_hyper_catalog(
            &mut output,
            "Wing II",
            "catalog.md",
            &format!("**Snapshot limitation:** old\n\n{table}"),
        )
        .unwrap();
        assert!(output.contains("51 sampled runs"));
        assert!(output.contains("Runs 1–50"));
        assert!(output.contains("Runs 51–51"));
        assert!(output.contains("predates the correction"));
        for row in &rows {
            assert_eq!(output.matches(row).count(), 1);
        }

        output.clear();
        append_hyper_catalog(&mut output, "Wing II", "catalog.md", &table).unwrap();
        assert!(!output.contains("predates the correction"));
        assert!(append_hyper_catalog(&mut output, "Wing II", "catalog.md", "no table").is_err());
    }
}
