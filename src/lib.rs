//! Greets people. Replace this example with your library.

use std::{error::Error, fmt};

/// There is nobody to greet: the name is empty.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EmptyName;

impl fmt::Display for EmptyName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("the name is empty")
    }
}

impl Error for EmptyName {}

/// Returns a greeting for `name`, without the spaces around it.
///
/// # Errors
///
/// Returns [`EmptyName`] when `name` has nothing but spaces.
///
/// # Examples
///
/// ```
/// assert_eq!(my_project::greet(" Ada ")?, "Hello, Ada!");
/// # Ok::<(), my_project::EmptyName>(())
/// ```
pub fn greet(name: &str) -> Result<String, EmptyName> {
    match name.trim() {
        "" => Err(EmptyName),
        name => Ok(format!("Hello, {name}!")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_an_empty_name() {
        assert_eq!(greet("  "), Err(EmptyName));
    }
}
