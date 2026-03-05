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
