//! Static checks of the release workflows under `.github/workflows/`.
//! The folder is absent in the unpacked crate file: the test then prints a note and passes.

use std::collections::BTreeSet;
use std::fs;
use std::path::PathBuf;
use std::process::Command;

fn workflows() -> Option<Vec<(String, String)>> {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join(".github")
        .join("workflows");
    if !dir.is_dir() {
        println!("no .github/workflows folder here; skipped");
        return None;
    }
    let mut out = Vec::new();
    for entry in fs::read_dir(&dir).expect("read workflows folder") {
        let path = entry.expect("entry").path();
        if path.extension().and_then(|e| e.to_str()) == Some("yml") {
            let name = path
                .file_name()
                .expect("name")
                .to_string_lossy()
                .into_owned();
            out.push((name, fs::read_to_string(&path).expect("read workflow")));
        }
    }
    out.sort();
    Some(out)
}

/// Split the text of a workflow into (job name, job text).
fn jobs(text: &str) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
    let mut in_jobs = false;
    for line in text.lines() {
        if line == "jobs:" {
            in_jobs = true;
            continue;
        }
        if !in_jobs {
            continue;
        }
        if !line.starts_with(' ') && !line.is_empty() {
            in_jobs = false;
            continue;
        }
        let is_key =
            line.starts_with("  ") && !line.starts_with("   ") && line.trim_end().ends_with(':');
        if is_key {
            out.push((line.trim().trim_end_matches(':').to_string(), String::new()));
        } else if let Some(last) = out.last_mut() {
            last.1.push_str(line);
            last.1.push('\n');
        }
    }
    out
}

fn lib_names(text: &str) -> BTreeSet<String> {
    let mut names = BTreeSet::new();
    let bytes: Vec<char> = text.chars().collect();
    let mut i = 0;
    while i + 4 <= bytes.len() {
        let word_start = i == 0 || !(bytes[i - 1].is_ascii_alphanumeric() || bytes[i - 1] == '_');
        if word_start && bytes[i..i + 4].iter().collect::<String>() == "LIB_" {
            let mut j = i;
            while j < bytes.len()
                && (bytes[j].is_ascii_uppercase() || bytes[j].is_ascii_digit() || bytes[j] == '_')
            {
                j += 1;
            }
            names.insert(bytes[i..j].iter().collect());
            i = j;
        } else {
            i += 1;
        }
    }
    names
}

#[test]
fn every_lib_name_is_defined() {
    let Some(files) = workflows() else { return };
    for (name, text) in &files {
        for lib in lib_names(text) {
            let defined = text
                .lines()
                .any(|l| l.trim_start().starts_with(&format!("{lib}:")));
            assert!(defined, "{name}: ${lib} is used but not defined");
        }
    }
}

#[test]
fn each_job_installs_what_it_calls() {
    let Some(files) = workflows() else { return };
    for (name, text) in &files {
        for (job, body) in jobs(text) {
            let lines: Vec<&str> = body.lines().collect();
            for (n, line) in lines.iter().enumerate() {
                let t = line.trim_start();
                if t.starts_with('#') {
                    continue;
                }
                let before = lines[..n].join("\n");
                if t.contains("cpanm ") && !t.contains("apt-get") {
                    assert!(
                        before.contains("install -y cpanminus"),
                        "{name}/{job}: cpanm is not installed before use"
                    );
                    assert!(
                        before.contains("PERL5LIB=") && before.contains("GITHUB_ENV"),
                        "{name}/{job}: PERL5LIB is not set in GITHUB_ENV"
                    );
                }
                if t.contains("-m pytest") {
                    assert!(
                        before.contains("pytest") && before.contains("pip install"),
                        "{name}/{job}: pytest is not installed before use"
                    );
                }
                let java =
                    t.starts_with("javac ") || t.starts_with("java ") || t.starts_with("mvn ");
                if java {
                    assert!(
                        before.contains("actions/setup-java@"),
                        "{name}/{job}: no setup-java step before the Java call"
                    );
                }
            }
        }
    }
}

#[test]
fn maven_uses_only_setup_java() {
    let Some(files) = workflows() else { return };
    for (name, text) in files.iter().filter(|(n, _)| n == "maven.yml") {
        assert!(
            !text.contains("JAVA_HOME_"),
            "{name}: names a machine JAVA_HOME variable"
        );
        assert!(!text.contains("select-jdk"), "{name}: searches for a Java");
    }
}

fn verify_script(text: &str) -> String {
    let mut out = Vec::new();
    let mut active = false;
    for line in text.lines() {
        if line.contains("name: Verify tag version") {
            active = true;
            continue;
        }
        if active && line.trim() == "run: |" {
            continue;
        }
        if active && line.starts_with("          ") {
            // stop before the network call
            if line.trim_start().starts_with("slug=") {
                break;
            }
            if !line.trim_start().starts_with("TAG:") {
                out.push(line.trim_start().to_string());
            }
        }
    }
    out.join("\n")
}

fn run_verify(script: &str, tag: &str) -> bool {
    let dir = std::env::temp_dir().join(format!(
        "cgt-cpan-{}-{}",
        std::process::id(),
        tag.replace('/', "_")
    ));
    fs::create_dir_all(&dir).expect("temp dir");
    fs::write(dir.join("Math-RiceMath-Cgt-0.2.0.tar.gz"), "").expect("tarball");
    let status = Command::new("bash")
        .args(["-e", "-c", script])
        .current_dir(&dir)
        .env("TAG", tag)
        .status();
    let _ = fs::remove_dir_all(&dir);
    status.map(|s| s.success()).unwrap_or(false)
}

#[test]
fn cpan_tag_check_accepts_matching_tags_only() {
    let Some(files) = workflows() else { return };
    let Some((_, text)) = files.iter().find(|(n, _)| n == "cpan.yml") else {
        panic!("cpan.yml is missing")
    };
    if Command::new("bash").arg("-c").arg("true").status().is_err() {
        println!("no bash; skipped");
        return;
    }
    let script = verify_script(text);
    assert!(
        script.contains("basename"),
        "the step must take the basename of the tarball"
    );
    assert!(run_verify(&script, "v0.2.0"));
    assert!(run_verify(&script, "perl-v0.2.0"));
    assert!(!run_verify(&script, "v0.2.1"));
}
