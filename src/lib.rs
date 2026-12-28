#![doc(html_root_url = "https://docs.rs/trush/0.0.1")]
//! trush
//!

/// add
pub fn add(left: u64, right: u64) -> u64 {
  left + right
}

/// test with [-- --nocapture] or [-- --show-output]
#[cfg(test)]
mod tests {
  use super::*;

  /// test lib
  #[test]
  fn test_lib() {
    let result = add(2, 2);
    assert_eq!(result, 4);
  }
}
