//! Check the money function list and reject incomplete function blocks.
#![cfg(test)]

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

#[cfg(test)]
fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

#[cfg(test)]
fn check_block(name: &str, lines: &[&str]) -> Result<(), String> {
    let inputs: Vec<_> = lines
        .iter()
        .filter(|line| line.starts_with("Input:"))
        .collect();
    let has = |prefix: &str| {
        lines
            .iter()
            .any(|line| line.starts_with(prefix) && line.len() > prefix.len())
    };
    let examples = lines
        .iter()
        .filter(|line| line.starts_with("- ") && line.contains(" -> "))
        .count();
    let valid_name = name.as_bytes().first().is_some_and(u8::is_ascii_lowercase)
        && name
            .bytes()
            .all(|c| c.is_ascii_lowercase() || c == b'_' || c.is_ascii_digit());
    if !valid_name
        || inputs.is_empty()
        || inputs
            .iter()
            .any(|line| !line.contains(" | range: ") || !line.contains(" | unit: "))
    {
        return Err(format!(
            "{name}: missing input unit or range, or invalid name"
        ));
    }
    if !has("Formula:") || !has("Result:") || !has("Errors:") || examples < 3 {
        return Err(format!(
            "{name}: missing formula, result, errors or three worked values"
        ));
    }
    if !["Source:", "Derivation:", "Definition:"]
        .iter()
        .any(|prefix| has(prefix))
    {
        return Err(format!("{name}: missing source, derivation or definition"));
    }
    Ok(())
}

#[cfg(test)]
fn check_list(text: &str, existing: &BTreeSet<String>) -> Result<BTreeSet<String>, String> {
    let mut names = BTreeSet::new();
    let mut in_part = false;
    let mut count = 0;
    let mut name = None;
    let mut lines = Vec::new();
    for line in text.lines().chain(core::iter::once("## End")) {
        if line.starts_with("## ") || line.starts_with("### ") {
            if let Some(current) = name.take() {
                check_block(current, &lines)?;
                lines.clear();
            }
            if let Some(heading) = line.strip_prefix("## ") {
                if count > 14 {
                    return Err(format!("part has {count} functions; maximum is 14"));
                }
                count = 0;
                in_part = heading.starts_with("Part ");
            } else if let Some(current) = line.strip_prefix("### ") {
                if !names.insert(current.to_owned()) {
                    return Err(format!("{current}: duplicate function name"));
                }
                if in_part {
                    if existing.contains(current) {
                        return Err(format!("{current}: already public in src/"));
                    }
                    count += 1;
                    name = Some(current);
                }
            }
        } else if name.is_some() {
            lines.push(line);
        }
    }
    if names.is_empty() {
        return Err("no function blocks".to_owned());
    }
    Ok(names)
}

#[cfg(test)]
fn public_names(directory: &Path) -> Result<BTreeSet<String>, Box<dyn core::error::Error>> {
    let mut names = BTreeSet::new();
    for entry in fs::read_dir(directory)? {
        let path = entry?.path();
        if path.is_dir() {
            names.extend(public_names(&path)?);
        } else if path.extension().is_some_and(|extension| extension == "rs") {
            let text = fs::read_to_string(path)?;
            let words: Vec<_> = text
                .split(|c: char| !c.is_alphanumeric() && c != '_' && c != '(' && c != ')')
                .filter(|word| !word.is_empty())
                .collect();
            for (index, word) in words.iter().enumerate() {
                if *word != "pub" {
                    continue;
                }
                let mut tail = words.iter().skip(index + 1);
                let mut next = tail.next();
                while next.is_some_and(|word| {
                    matches!(*word, "const" | "async" | "unsafe" | "extern" | "C")
                }) {
                    next = tail.next();
                }
                if next == Some(&"fn") {
                    if let Some(identifier) = tail.next() {
                        names.insert(
                            identifier
                                .split('(')
                                .next()
                                .unwrap_or(identifier)
                                .to_owned(),
                        );
                    }
                }
            }
        }
    }
    Ok(names)
}

#[cfg(test)]
fn sample() -> &'static str {
    "## Part 1: Sample\n### example_amount\nInput: amount | unit: minor units | range: 0..=10\nResult: minor units\nFormula: result = amount\nErrors: outside range\nDefinition: identity\n- 1 -> 1\n- 2 -> 2\n- 3 -> 3\n"
}

#[test]
fn money_list_has_complete_blocks() -> Result<(), Box<dyn core::error::Error>> {
    let path = root().join("docs/expansion/money.md");
    if !path.exists() && !root().join(".git").exists() {
        eprintln!("money list is absent from the unpacked package; repository check skipped");
        return Ok(());
    }
    check_list(&fs::read_to_string(path)?, &BTreeSet::new())?;
    Ok(())
}

#[test]
fn money_list_has_no_existing_public_function() -> Result<(), Box<dyn core::error::Error>> {
    let path = root().join("docs/expansion/money.md");
    if !path.exists() && !root().join(".git").exists() {
        eprintln!("money list is absent from the unpacked package; repository check skipped");
        return Ok(());
    }
    check_list(
        &fs::read_to_string(path)?,
        &public_names(&root().join("src"))?,
    )?;
    Ok(())
}

#[test]
fn money_list_rejects_missing_worked_value() {
    let bad = sample().replace("- 2 -> 2\n", "");
    let error = check_list(&bad, &BTreeSet::new()).expect_err("two values must fail");
    assert!(error.contains("example_amount"), "{error}");
}

#[test]
fn money_list_rejects_other_bad_blocks() {
    assert!(check_list(sample(), &BTreeSet::new()).is_ok());
    for removed in [
        " | range: 0..=10",
        " | unit: minor units",
        "Formula: result = amount",
        "Definition: identity",
    ] {
        assert!(
            check_list(&sample().replace(removed, ""), &BTreeSet::new()).is_err(),
            "accepted missing {removed}"
        );
    }
    let duplicate = format!("{}{}", sample(), sample());
    assert!(check_list(&duplicate, &BTreeSet::new()).is_err());
    let existing = BTreeSet::from(["example_amount".to_owned()]);
    assert!(check_list(sample(), &existing).is_err());
    let mut oversized = "## Part 1: Too many\n".to_owned();
    for index in 0..15 {
        oversized.push_str(
            &sample()
                .replace("## Part 1: Sample\n", "")
                .replace("example_amount", &format!("amount_{index}")),
        );
    }
    assert!(check_list(&oversized, &BTreeSet::new()).is_err());
}

#[test]
fn money_list_detects_public_source_collision() -> Result<(), Box<dyn core::error::Error>> {
    let existing = public_names(&root().join("src"))?;
    assert!(
        existing.contains("divide_rounded"),
        "source scan missed divide_rounded"
    );
    let collision = sample().replace("example_amount", "divide_rounded");
    let error = check_list(&collision, &existing).expect_err("existing public function must fail");
    assert!(error.contains("divide_rounded"), "{error}");
    Ok(())
}
