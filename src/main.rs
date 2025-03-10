use {
    roxmltree::Document,
    std::{borrow::Cow, io},
};

macro_rules! warning {
    ($($arg:tt)*) => {
        eprintln!("WARNING: {}", format!($($arg)*));
    };
}

fn main() {
    if let Err(err) = run() {
        eprintln!("{}", err);
        std::process::exit(1);
    }
}

fn run() -> Result<(), Cow<'static, str>> {
    let feed = io::read_to_string(io::stdin())
        .map_err(|err| format!("Failed to read from stdin: {}", err))?;
    let doc = Document::parse(&feed).map_err(|_| "Unsupported feed format: Not valid XML")?;
    let root_elem = doc.root_element();
    let mut atom_feed = false;
    for namespace in root_elem.namespaces() {
        if namespace.uri() == "http://www.w3.org/2005/Atom" {
            atom_feed = true;
            break;
        }
    }
    if atom_feed {
        run_atom(&doc);
        Ok(())
    } else {
        Err("Unsupported feed format".into())
    }
}

fn run_atom(doc: &Document) {
    let entries = doc
        .root_element()
        .children()
        .filter(|child| child.has_tag_name("entry"));
    for entry in entries {
        let link = entry
            .children()
            .filter_map(|child| {
                if child.has_tag_name("link")
                    && matches!(child.attribute("rel"), Some("alternate") | None)
                {
                    child.attribute("href")
                } else {
                    None
                }
            })
            .next();
        if let Some(link) = link {
            println!("{}", link);
        } else {
            let title = entry
                .children()
                .filter(|child| child.has_tag_name("title") && child.is_text())
                .filter_map(|child| child.text())
                .next();
            if let Some(title) = title {
                warning!("No link found for entry '{}'", title);
            } else {
                warning!("No link found for entry");
            }
        }
    }
}

