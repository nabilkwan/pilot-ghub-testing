pub fn add(left: u64, right: u64) -> u64 {
    left + right
}

pub fn subtract(left: u64, right: u64) -> Option<u64> {
    left.checked_sub(right)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        let result = add(2, 2);
        assert_eq!(result, 4);
    }

    #[test]
    fn subtract_returns_difference() {
        assert_eq!(subtract(5, 3), Some(2));
    }

    #[test]
    fn subtract_equal_numbers_returns_zero() {
        assert_eq!(subtract(4, 4), Some(0));
    }

    #[test]
    fn subtract_returns_none_when_right_is_larger() {
        assert_eq!(subtract(3, 5), None);
    }
}
