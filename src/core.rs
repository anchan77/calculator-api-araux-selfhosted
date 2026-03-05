/// Core calculator functions.

use thiserror::Error;

/// Errors that can occur during core arithmetic operations.
#[derive(Debug, Error)]
pub enum CoreError {
    #[error("Cannot divide by zero")]
    DivisionByZero,
}

/// Add two numbers.
pub fn add(a: f64, b: f64) -> f64 {
    a + b
}

/// Subtract b from a.
pub fn subtract(a: f64, b: f64) -> f64 {
    a - b
}

/// Multiply two numbers.
pub fn multiply(a: f64, b: f64) -> f64 {
    a * b
}

/// Divide a by b.
///
/// Returns an error if b is zero.
pub fn divide(a: f64, b: f64) -> Result<f64, CoreError> {
    if b == 0.0 {
        return Err(CoreError::DivisionByZero);
    }
    Ok(a / b)
}

#[cfg(test)]
mod tests {
    use super::*;

    // --- add tests ---
    #[test]
    fn test_add_positive_numbers() {
        assert_eq!(add(2.0, 3.0), 5.0);
    }

    #[test]
    fn test_add_negative_numbers() {
        assert_eq!(add(-2.0, -3.0), -5.0);
    }

    #[test]
    fn test_add_mixed_sign() {
        assert_eq!(add(-2.0, 3.0), 1.0);
    }

    #[test]
    fn test_add_with_zero() {
        assert_eq!(add(5.0, 0.0), 5.0);
        assert_eq!(add(0.0, 5.0), 5.0);
    }

    #[test]
    fn test_add_decimals() {
        let result = add(1.1, 2.2);
        assert!((result - 3.3).abs() < 1e-10);
    }

    // --- subtract tests ---
    #[test]
    fn test_subtract_positive_numbers() {
        assert_eq!(subtract(5.0, 3.0), 2.0);
    }

    #[test]
    fn test_subtract_negative_numbers() {
        assert_eq!(subtract(-2.0, -3.0), 1.0);
    }

    #[test]
    fn test_subtract_with_zero() {
        assert_eq!(subtract(5.0, 0.0), 5.0);
        assert_eq!(subtract(0.0, 5.0), -5.0);
    }

    #[test]
    fn test_subtract_equal_numbers() {
        assert_eq!(subtract(7.0, 7.0), 0.0);
    }

    // --- multiply tests ---
    #[test]
    fn test_multiply_positive_numbers() {
        assert_eq!(multiply(3.0, 4.0), 12.0);
    }

    #[test]
    fn test_multiply_negative_numbers() {
        assert_eq!(multiply(-3.0, -4.0), 12.0);
    }

    #[test]
    fn test_multiply_mixed_sign() {
        assert_eq!(multiply(-3.0, 4.0), -12.0);
    }

    #[test]
    fn test_multiply_with_zero() {
        assert_eq!(multiply(5.0, 0.0), 0.0);
        assert_eq!(multiply(0.0, 5.0), 0.0);
    }

    #[test]
    fn test_multiply_large_numbers() {
        assert_eq!(multiply(1000.0, 1000.0), 1_000_000.0);
    }

    // --- divide tests ---
    #[test]
    fn test_divide_positive_numbers() {
        assert_eq!(divide(10.0, 2.0).unwrap(), 5.0);
    }

    #[test]
    fn test_divide_negative_numbers() {
        assert_eq!(divide(-10.0, -2.0).unwrap(), 5.0);
    }

    #[test]
    fn test_divide_mixed_sign() {
        assert_eq!(divide(-10.0, 2.0).unwrap(), -5.0);
    }

    #[test]
    fn test_divide_result_is_fraction() {
        assert_eq!(divide(7.0, 2.0).unwrap(), 3.5);
    }

    #[test]
    fn test_divide_by_zero_returns_error() {
        let result = divide(10.0, 0.0);
        assert!(result.is_err());
        let err = result.unwrap_err();
        assert_eq!(err.to_string(), "Cannot divide by zero");
    }

    #[test]
    fn test_divide_zero_by_nonzero() {
        assert_eq!(divide(0.0, 5.0).unwrap(), 0.0);
    }
}
