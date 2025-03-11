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
    let mut rss_feed = false;
    for namespace in root_elem.namespaces() {
        if namespace.uri() == "http://www.w3.org/2005/Atom" {
            if root_elem.has_tag_name("feed") {
                atom_feed = true;
            } else if root_elem.has_tag_name("rss") {
                rss_feed = true;
            }
            break;
        }
    }
    assert!(!(atom_feed && rss_feed));
    if atom_feed {
        run_atom(&doc);
        Ok(())
    } else if rss_feed {
        run_rss(&doc)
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
                .filter(|child| child.has_tag_name("title"))
                .filter_map(|child| child.text())
                .next();
            if let Some(title) = title {
                warning!("No link found for entry '{title}'");
            } else {
                warning!("No link found for entry");
            }
        }
    }
}

fn run_rss(doc: &Document) -> Result<(), Cow<'static, str>> {
    let channel = doc
        .root_element()
        .children()
        .find(|child| child.has_tag_name("channel"))
        .ok_or("No channel found in RSS feed")?;
    let items = channel
        .children()
        .filter(|child| child.has_tag_name("item"));
    for item in items {
        let link = item
            .children()
            .filter(|child| child.has_tag_name("link"))
            .filter_map(|child| child.text())
            .next();
        if let Some(link) = link {
            println!("{link}");
        } else {
            let title = item
                .children()
                .filter(|child| child.has_tag_name("title"))
                .filter_map(|child| child.text())
                .next();
            if let Some(title) = title {
                warning!("No link found for item '{title}'");
            } else {
                warning!("No link found for item");
            }
        }
    }
    Ok(())
}
