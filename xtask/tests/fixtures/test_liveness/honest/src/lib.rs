//! FW-60.04 honest fixture: production code with no placeholder.

/// Halves an even number.
pub fn halve(x: u32) -> Option<u32> {
    (x % 2 == 0).then_some(x / 2)
}

#[cfg(test)]
mod tests {
    // A placeholder inside test code is not production code.
    #[allow(dead_code)]
    fn later() -> u8 {
        todo!()
    }

    #[test]
    fn halves_four() {
        assert_eq!(super::halve(4), Some(2));
    }
}
