use crate::error::{CoreError, Result};
use std::path::Path;

pub fn page_filename(pos: usize, original: &str) -> Option<String> {
    let ext = Path::new(original).extension()?.to_str()?;

    Some(format!("{:03}.{}", pos + 1, ext))
}

pub async fn save_page(bytes: &[u8], path: &Path) -> Result<()> {
    let Some(parent) = path.parent() else {
        return Err(CoreError::InvalidParent);
    };

    tokio::fs::create_dir_all(parent).await?;

    Ok(tokio::fs::write(path, bytes).await?)
}

// Only compile this module when running `cargo test`,
// so tests never end up in the real app.
#[cfg(test)]
mod tests {
    // Tests live in their own module, so bring in everything
    // from the file above, including private functions.
    use super::*;

    // #[test] marks a function for `cargo test` to run.
    // Name it after the behavior you expect, so a failure
    // tells you what broke without opening the code.
    #[test]
    fn first_page_is_numbered_001() {
        // Arrange: set up the input.
        let original = "1-f7a76de1.png";

        // Act: call the function once.
        let result = page_filename(0, original);

        // Assert: compare what you got with what you expected.
        // If they differ, the test fails and prints both.
        assert_eq!(result, Some(String::from("001.png")));
    }

    // Use different values from the first test. Otherwise a
    // function that always returned "001.png" would pass.
    #[test]
    fn tenth_page_keeps_its_jpg_extension() {
        let result = page_filename(9, "10-ab12.jpg");

        assert_eq!(result, Some(String::from("010.jpg")));
    }

    // Test the bad input too, not only the happy path.
    #[test]
    fn name_without_extension_returns_none() {
        let result = page_filename(0, "page");

        assert_eq!(result, None);
    }

    #[test]
    fn page_100_gets_no_extra_zeros() {
        let result = page_filename(99, "100-ab12.jpg");

        assert_eq!(result, Some(String::from("100.jpg")));
    }
}
