//! Core calculator functions.

use thiserror::Error;

/// Errors that can occur during arithmetic operations.
#[derive(Debug, Error)]
pub enum CoreError {
    /// Division by zero was attempted.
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
/// Returns `Err(CoreError::DivisionByZero)` if b is zero.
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
        assert_eq!(add(0.0, 5.0), 5.0);
        assert_eq!(add(5.0, 0.0), 5.0);
    }

    #[test]
    fn test_add_both_zero() {
        assert_eq!(add(0.0, 0.0), 0.0);
    }

    #[test]
    fn test_add_decimals() {
        let result = add(1.5, 2.3);
        assert!((result - 3.8).abs() < f64::EPSILON);
    }

    // --- subtract tests ---

    #[test]
    fn test_subtract_positive_numbers() {
        assert_eq!(subtract(5.0, 3.0), 2.0);
    }

    #[test]
    fn test_subtract_negative_numbers() {
        assert_eq!(subtract(-5.0, -3.0), -2.0);
    }

    #[test]
    fn test_subtract_mixed_sign() {
        assert_eq!(subtract(-2.0, 3.0), -5.0);
    }

    #[test]
    fn test_subtract_with_zero() {
        assert_eq!(subtract(5.0, 0.0), 5.0);
        assert_eq!(subtract(0.0, 5.0), -5.0);
    }

    #[test]
    fn test_subtract_equal_numbers() {
        assert_eq!(subtract(5.0, 5.0), 0.0);
    }

    // --- multiply tests ---

    #[test]
    fn test_multiply_positive_numbers() {
        assert_eq!(multiply(2.0, 3.0), 6.0);
    }

    #[test]
    fn test_multiply_negative_numbers() {
        assert_eq!(multiply(-2.0, -3.0), 6.0);
    }

    #[test]
    fn test_multiply_mixed_sign() {
        assert_eq!(multiply(-2.0, 3.0), -6.0);
    }

    #[test]
    fn test_multiply_with_zero() {
        assert_eq!(multiply(5.0, 0.0), 0.0);
        assert_eq!(multiply(0.0, 5.0), 0.0);
    }

    #[test]
    fn test_multiply_with_one() {
        assert_eq!(multiply(5.0, 1.0), 5.0);
    }

    #[test]
    fn test_multiply_large_numbers() {
        assert_eq!(multiply(1000000.0, 1000000.0), 1000000000000.0);
    }

    // --- divide tests ---

    #[test]
    fn test_divide_positive_numbers() {
        assert_eq!(divide(6.0, 3.0).unwrap(), 2.0);
    }

    #[test]
    fn test_divide_negative_numbers() {
        assert_eq!(divide(-6.0, -3.0).unwrap(), 2.0);
    }

    #[test]
    fn test_divide_mixed_sign() {
        assert_eq!(divide(-6.0, 3.0).unwrap(), -2.0);
    }

    #[test]
    fn test_divide_with_decimal_result() {
        assert_eq!(divide(7.0, 2.0).unwrap(), 3.5);
    }

    #[test]
    fn test_divide_zero_numerator() {
        assert_eq!(divide(0.0, 5.0).unwrap(), 0.0);
    }

    #[test]
    fn test_divide_by_zero() {
        let result = divide(5.0, 0.0);
        assert!(result.is_err());
        let err = result.unwrap_err();
        assert_eq!(err.to_string(), "Cannot divide by zero");
    }

    #[test]
    fn test_divide_by_one() {
        assert_eq!(divide(5.0, 1.0).unwrap(), 5.0);
    }
}
