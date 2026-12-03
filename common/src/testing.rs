use std::fmt::Display;
use std::fs;
use tracing::debug;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TestCase {
    pub name: String,
    pub part1: Option<String>,
    pub part2: Option<String>,
    pub input: String,
}

/// Parse a single multi-case test file into [`TestCase`] entries.
///
/// Format:
/// ```text
/// # Lines before the first `===` header are ignored (comments/notes).
/// === part1: 16
/// roygbv
/// === part2: 32
/// rrggbb
/// === example 3 | part1: 100, part2: 200
/// 1 2 3
/// 4 5 6
/// ```
///
/// Header rules:
/// - Each test case starts with a line beginning with `===`.
/// - Optional case name before `|` (defaults to `case <N>`).
/// - Comma-separated `part1: <expected>` and/or `part2: <expected>` pairs.
/// - Expected value `_` or omitted means that part is skipped for this case.
pub fn parse_test_cases(contents: &str) -> Vec<TestCase> {
    let mut cases = Vec::new();
    let mut current_header: Option<&str> = None;
    let mut current_lines: Vec<&str> = Vec::new();

    for line in contents.lines() {
        if let Some(header) = line.strip_prefix("===") {
            if let Some(prev_header) = current_header.take() {
                cases.push(build_case(cases.len() + 1, prev_header, &current_lines));
                current_lines.clear();
            }
            current_header = Some(header.trim());
        } else if current_header.is_some() {
            current_lines.push(line);
        }
    }

    if let Some(prev_header) = current_header {
        cases.push(build_case(cases.len() + 1, prev_header, &current_lines));
    }

    cases
}

fn build_case(index: usize, header: &str, lines: &[&str]) -> TestCase {
    let (name, spec) = match header.split_once('|') {
        Some((label, rest)) => (label.trim().to_string(), rest.trim()),
        None => (format!("case {index}"), header),
    };

    let mut part1 = None;
    let mut part2 = None;

    for entry in spec.split(',') {
        let entry = entry.trim();
        if entry.is_empty() {
            continue;
        }
        let (key, val) = entry
            .split_once(':')
            .unwrap_or_else(|| panic!("Invalid test header entry '{entry}' in '{header}'"));
        let val = val.trim();
        let expected = if val.is_empty() || val == "_" {
            None
        } else {
            Some(val.to_string())
        };

        match key.trim() {
            "part1" | "p1" => part1 = expected,
            "part2" | "p2" => part2 = expected,
            other => panic!("Unknown test header key '{other}' in '{header}'"),
        }
    }

    TestCase {
        name,
        part1,
        part2,
        input: lines.join("\n"),
    }
}

/// Run all cases in `path` that specify a `part1` expected value.
pub fn run_part1_cases<I, R>(
    path: &str,
    parse: impl Fn(&str) -> I,
    part1: impl Fn(&I) -> R,
) where
    R: Display,
{
    let contents = fs::read_to_string(path)
        .unwrap_or_else(|e| panic!("Failed to read test file '{path}': {e}"));
    let cases = parse_test_cases(&contents);

    let mut ran = 0;
    for case in cases {
        if let Some(expected) = case.part1 {
            debug!(case = %case.name, "Running part1 test case");
            let parsed = parse(&case.input);
            let actual = part1(&parsed).to_string();
            assert_eq!(
                actual, expected,
                "part1 failed for '{}' (in {})",
                case.name, path
            );
            ran += 1;
        }
    }

    debug!(ran, path, "Finished part1 test cases");
}

/// Run all cases in `path` that specify a `part2` expected value.
pub fn run_part2_cases<I, R>(
    path: &str,
    parse: impl Fn(&str) -> I,
    part2: impl Fn(&I) -> R,
) where
    R: Display,
{
    let contents = fs::read_to_string(path)
        .unwrap_or_else(|e| panic!("Failed to read test file '{path}': {e}"));
    let cases = parse_test_cases(&contents);

    let mut ran = 0;
    for case in cases {
        if let Some(expected) = case.part2 {
            debug!(case = %case.name, "Running part2 test case");
            let parsed = parse(&case.input);
            let actual = part2(&parsed).to_string();
            assert_eq!(
                actual, expected,
                "part2 failed for '{}' (in {})",
                case.name, path
            );
            ran += 1;
        }
    }

    debug!(ran, path, "Finished part2 test cases");
}

/// Initialize test logging and run all `part1` cases in `path` against `solution`.
pub fn test_part1<S: crate::Solution>(solution: &S, path: &str) {
    crate::init_test_logging();
    run_part1_cases(path, |s| solution.parse(s), |i| solution.part1(i));
}

/// Initialize test logging and run all `part2` cases in `path` against `solution`.
pub fn test_part2<S: crate::Solution>(solution: &S, path: &str) {
    crate::init_test_logging();
    run_part2_cases(path, |s| solution.parse(s), |i| solution.part2(i));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_multiple_cases_and_ignores_preamble() {
        let content = "\
# Comment before first case
Ignored text

=== part1: 16
roygbv
=== part2: 32
rrggbb
=== shared example | part1: 100, part2: 200
1 2 3
4 5 6
=== skip p2 | p1: hello, p2: _
world
";
        let cases = parse_test_cases(content);
        assert_eq!(cases.len(), 4);

        assert_eq!(cases[0].name, "case 1");
        assert_eq!(cases[0].part1.as_deref(), Some("16"));
        assert_eq!(cases[0].part2, None);
        assert_eq!(cases[0].input, "roygbv");

        assert_eq!(cases[1].name, "case 2");
        assert_eq!(cases[1].part1, None);
        assert_eq!(cases[1].part2.as_deref(), Some("32"));
        assert_eq!(cases[1].input, "rrggbb");

        assert_eq!(cases[2].name, "shared example");
        assert_eq!(cases[2].part1.as_deref(), Some("100"));
        assert_eq!(cases[2].part2.as_deref(), Some("200"));
        assert_eq!(cases[2].input, "1 2 3\n4 5 6");

        assert_eq!(cases[3].name, "skip p2");
        assert_eq!(cases[3].part1.as_deref(), Some("hello"));
        assert_eq!(cases[3].part2, None);
        assert_eq!(cases[3].input, "world");
    }
}
