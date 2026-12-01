//! BD-034.06 read-back (§48.2): `CONTRACT.md` `## Conformance tests` holds the G-VV-CG0-01 and G-VV-CG3-01 rows, and
//! every test they name exists. A missing row, or a named test that does not exist, fails; the planted cases below
//! prove the check can fail. Green does NOT prove the named tests pass (the test run does that).

use std::path::Path;

fn read_back(contract: &str, root: &Path, gates: &[&str]) -> Result<(), String> {
    let section = contract
        .split("## Conformance tests")
        .nth(1)
        .ok_or("no ## Conformance tests section")?;
    let section = section.split("\n## ").next().unwrap_or(section);
    for gate in gates {
        let row = section
            .lines()
            .find(|line| line.starts_with(&format!("| {gate} |")))
            .ok_or_else(|| format!("no conformance row for {gate}"))?;
        let cells: Vec<&str> = row.split('|').map(str::trim).collect();
        if cells.len() < 6 || cells[2].is_empty() {
            return Err(format!(
                "{gate}: the row must name its planted defect and its tests"
            ));
        }
        for column in [3, 4] {
            let names: Vec<&str> = cells[column].split('`').skip(1).step_by(2).collect();
            if names.is_empty() {
                return Err(format!("{gate}: column {column} names no test"));
            }
            for name in names {
                let (file, function) = name
                    .split_once("::")
                    .ok_or_else(|| format!("{gate}: {name} is not file::function"))?;
                let text = std::fs::read_to_string(root.join("tests").join(format!("{file}.rs")))
                    .map_err(|_| format!("{gate}: tests/{file}.rs does not exist"))?;
                if !text.contains(&format!("#[test]\nfn {function}(")) {
                    return Err(format!(
                        "{gate}: tests/{file}.rs has no #[test] fn {function}"
                    ));
                }
            }
        }
    }
    Ok(())
}

const GATES: &[&str] = &["G-VV-CG0-01", "G-VV-CG3-01"];

fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

fn contract() -> String {
    std::fs::read_to_string(root().join("CONTRACT.md")).unwrap()
}

#[test]
fn contract_conformance_rows_name_existing_tests() {
    read_back(&contract(), root(), GATES).unwrap();
}

#[test]
fn planted_missing_row_and_missing_test_fail_the_read_back() {
    let text = contract();
    let without: String = text
        .lines()
        .filter(|line| !line.starts_with("| G-VV-CG3-01 |"))
        .map(|line| format!("{line}\n"))
        .collect();
    assert!(
        read_back(&without, root(), GATES)
            .unwrap_err()
            .contains("G-VV-CG3-01")
    );
    let renamed = text.replace(
        "cg0_01::cg0_01_honest_balanced_urethane_step_certifies",
        "cg0_01::no_such_test",
    );
    assert_ne!(renamed, text);
    assert!(
        read_back(&renamed, root(), GATES)
            .unwrap_err()
            .contains("no_such_test")
    );
}
