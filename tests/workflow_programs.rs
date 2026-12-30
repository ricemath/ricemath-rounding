//! Given each release workflow, when it is read, then every `$LIB_` name is defined, each job that
//! calls `cpanm` or `pytest` installs it first, and each job with `javac`, `java` or `mvn` has the
//! setup-java step. The folder `.github/workflows` is absent from the unpacked crate file: then the
//! tests print a message and pass.

use std::path::Path;

/// Split a workflow into (job name, job text).
#[cfg(test)]
fn jobs(text: &str) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
    let mut in_jobs = false;
    for line in text.lines() {
        if line.starts_with("jobs:") {
            in_jobs = true;
        } else if in_jobs && !line.starts_with(' ') && !line.is_empty() && !line.starts_with('#') {
            in_jobs = false;
        } else if in_jobs
            && line.starts_with("  ")
            && !line.starts_with("   ")
            && line.trim_end().ends_with(':')
        {
            out.push((line.trim().trim_end_matches(':').to_string(), String::new()));
        } else if let Some(last) = out.last_mut().filter(|_| in_jobs) {
            last.1.push_str(line);
            last.1.push('\n');
        }
    }
    out
}

#[cfg(test)]
fn code_lines(text: &str) -> impl Iterator<Item = &str> {
    text.lines().filter(|l| !l.trim_start().starts_with('#'))
}

#[cfg(test)]
fn uses_program(text: &str, program: &str) -> Option<usize> {
    for line in code_lines(text) {
        let t = line
            .trim_start()
            .trim_start_matches("- ")
            .trim_start_matches("run: ");
        let has = t
            .split(|c: char| !(c.is_alphanumeric() || c == '_' || c == '-' || c == '.'))
            .next()
            .is_some_and(|w| w == program)
            || line.contains(&format!("&& {program} "))
            || line.contains(&format!("\"$(which {program}"));
        if has && !line.contains("name:") && !line.contains("pip install") {
            return text.find(line);
        }
    }
    None
}

/// Return the faults of one workflow text.
#[cfg(test)]
fn faults(file: &str, text: &str) -> Vec<String> {
    let mut found = Vec::new();
    let code: String = code_lines(text).collect::<Vec<_>>().join("\n");
    let mut names: Vec<String> = Vec::new();
    for part in code.split("LIB_").skip(1) {
        let tail: String = part
            .chars()
            .take_while(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || *c == '_')
            .collect();
        names.push(format!("LIB_{tail}"));
    }
    for name in names {
        let defined = code.contains(&format!("{name}:"))
            || code.contains(&format!("{name}="))
            || code.contains(&format!("{name} "));
        let defined = defined
            && code.lines().any(|l| {
                let t = l.trim_start();
                t.starts_with(&format!("{name}:"))
                    || t.contains(&format!("\"{name}="))
                    || t.contains(&format!("echo \"{name}="))
            });
        if !defined {
            found.push(format!("{file}: {name} is not defined"));
        }
    }
    for (job, body) in jobs(text) {
        if let Some(at) = uses_program(&body, "cpanm") {
            let before = &body[..at];
            if !(before.contains("install -y cpanminus")
                && before.contains("PERL5LIB=")
                && before.contains("GITHUB_ENV"))
            {
                found.push(format!(
                    "{file}: job {job} calls cpanm with no earlier install and PERL5LIB"
                ));
            }
        }
        if let Some(at) = uses_program(&body, "pytest") {
            if !body[..at].contains("pip install pytest") {
                found.push(format!(
                    "{file}: job {job} calls pytest with no earlier install"
                ));
            }
        }
        let java = ["javac", "java", "mvn"]
            .iter()
            .any(|p| uses_program(&body, p).is_some());
        if java && !body.contains("actions/setup-java@") {
            found.push(format!(
                "{file}: job {job} uses Java with no setup-java step"
            ));
        }
    }
    found
}

#[test]
fn workflows_define_names_and_install_their_programs() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join(".github/workflows");
    if !dir.is_dir() {
        println!("no .github/workflows folder here; the test passes");
        return;
    }
    let mut all = Vec::new();
    let mut seen = 0;
    for entry in std::fs::read_dir(&dir).expect("workflow folder reads") {
        let path = entry.expect("entry reads").path();
        if path.extension().is_some_and(|e| e == "yml") {
            let text = std::fs::read_to_string(&path).expect("workflow reads");
            let name = path
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default();
            all.extend(faults(&name, &text));
            seen += 1;
        }
    }
    assert!(seen > 5, "too few workflows: {seen}");
    assert!(all.is_empty(), "{all:#?}");
}

#[test]
fn undefined_lib_name_fails_and_is_named() {
    let bad = "env:\n  LIB_A: x\njobs:\n  t:\n    steps:\n      - run: echo \"$LIB_A $LIB_B\"\n";
    let found = faults("bad.yml", bad);
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(found[0].contains("LIB_B"));
}

#[test]
fn cpanm_pytest_and_java_need_their_setup() {
    let bad = "jobs:\n  t:\n    steps:\n      - run: cpanm --notest X\n      - run: pytest -q\n      - run: javac A.java\n";
    let found = faults("bad.yml", bad);
    assert_eq!(found.len(), 3, "{found:?}");
    let good = "jobs:\n  t:\n    steps:\n      - run: |\n          sudo apt-get install -y cpanminus\n          echo \"PERL5LIB=x\" >> \"$GITHUB_ENV\"\n      - run: cpanm --notest X\n      - run: pip install pytest\n      - run: pytest -q\n      - uses: actions/setup-java@abc\n      - run: javac A.java\n";
    assert!(
        faults("good.yml", good).is_empty(),
        "{:?}",
        faults("good.yml", good)
    );
}
