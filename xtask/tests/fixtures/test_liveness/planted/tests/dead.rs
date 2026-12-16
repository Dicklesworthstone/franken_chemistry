//! FW-60.04 planted fixture: tests that cannot fail.

#[test]
fn computes_and_discards() {
    let x = fixture::halve(4);
    let _ = x;
}

#[test]
fn asserts_a_constant() {
    assert!(true);
}

#[test]
fn compares_a_value_with_itself() {
    let total = fixture::halve(8);
    assert_eq!(total, total);
}

#[test]
#[ignore]
fn ignored_with_no_bead() {
    assert_eq!(fixture::halve(2), 1);
}

#[test]
fn returns_ok_with_nothing_to_fail() -> Result<(), String> {
    let _ = fixture::halve(6);
    Ok(())
}
