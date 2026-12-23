//! The fixture results program: counts, line format, listed exceptions and repeatable output.
#![cfg(test)]

#[path = "../examples/fixture_results.rs"]
mod program;

/// Keeps the entry point of the program in use.
const _: fn() -> std::process::ExitCode = program::main;

#[test]
fn lines_plus_exceptions_equal_the_fixture_rows() {
    let report = program::render().unwrap();
    assert_eq!(report.lines + program::EXCEPTIONS.len(), report.rows);
    assert_eq!(report.rows, 12831);
    assert_eq!(report.text.lines().count(), report.lines + 1);
    let last = report.text.lines().last().unwrap();
    assert_eq!(last, format!("END {}", report.lines));
}

#[test]
fn two_runs_give_equal_text() {
    let first = program::render().unwrap();
    let second = program::render().unwrap();
    assert_eq!(first.text, second.text);
}

#[test]
fn each_line_has_eight_fields() {
    let report = program::render().unwrap();
    for line in report.text.lines().filter(|l| !l.starts_with("END ")) {
        let fields: Vec<&str> = line.split('\t').collect();
        assert_eq!(fields.len(), 8, "{line}");
        assert_eq!(fields[0], "R");
        assert!(["f64", "f32", "text"].contains(&fields[1]), "{line}");
        assert!(fields[2].parse::<usize>().is_ok(), "{line}");
        assert!(fields[3].contains(':'), "{line}");
        assert!(fields[6].parse::<i32>().is_ok(), "{line}");
        assert!(fields.iter().all(|f| !f.is_empty()), "{line}");
    }
}

#[test]
fn exceptions_are_listed_by_exact_name_with_a_reason() {
    let fixtures = include_str!("../../tests/fixtures/values.tsv");
    for (name, reason) in program::EXCEPTIONS {
        let (function, line) = name.split_once(':').unwrap();
        let line: usize = line.parse().unwrap();
        let row = fixtures.lines().nth(line - 1).unwrap();
        assert!(row.starts_with(function), "{name}");
        assert!(!reason.is_empty(), "{name}");
    }
    assert_eq!(program::EXCEPTIONS.len(), 0);
}
