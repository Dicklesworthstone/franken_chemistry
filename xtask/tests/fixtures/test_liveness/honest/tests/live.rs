//! FW-60.04 honest fixture: every test can fail, each in a different way.

fn check_halves(x: u32, want: u32) {
    assert_eq!(fixture::halve(x), Some(want), "{x}");
}

macro_rules! refuses {
    ($x:expr) => {
        assert!(fixture::halve($x).is_none())
    };
}

#[test]
fn through_a_helper() {
    check_halves(10, 5);
}

#[test]
fn through_a_macro() {
    refuses!(3);
}

#[test]
#[should_panic]
fn through_should_panic() {
    fixture::halve(3).expect("odd");
}

#[test]
fn through_a_result() -> Result<(), String> {
    let half = fixture::halve(4).ok_or("odd")?;
    if half == 2 { Ok(()) } else { Err(format!("{half}")) }
}

#[test]
#[ignore = "slow; tracked by FW-60.04"]
fn ignored_with_a_bead() {
    assert_eq!(fixture::halve(1_000_000), Some(500_000));
}
