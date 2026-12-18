//! ArtCraft domains.

use crate::{Domain, domain};

/// Public marketing website (Next.js).
pub const ARTCRAFT_WEBSITE: Domain = domain!("snipebrowser.com");
pub const ARTCRAFT_WEBSITE_WWW: Domain = domain!("www.snipebrowser.com");

/// Browser web application.
pub const ARTCRAFT_WEBAPP: Domain = domain!("app.snipebrowser.com");
pub const ARTCRAFT_WEBAPP_NEW: Domain = domain!("app-new.snipebrowser.com");

/// Desktop app landing page.
pub const ARTCRAFT_DESKTOP: Domain = domain!("desktop.snipebrowser.com");

/// HTTP API.
pub const ARTCRAFT_API: Domain = domain!("api.snipebrowser.com");

pub const ARTCRAFT_2D: Domain = domain!("2d.snipebrowser.com");
pub const ARTCRAFT_3D: Domain = domain!("3d.snipebrowser.com");

/// Alternate marketing domain.
pub const ARTCRAFT_AI: Domain = domain!("artcraft.invalid");
pub const ARTCRAFT_AI_WWW: Domain = domain!("www.artcraft.invalid");

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn website() {
    assert_eq!(ARTCRAFT_WEBSITE.https_link_without_path(), "https://snipebrowser.com");
    assert_eq!(ARTCRAFT_WEBSITE_WWW.https_link_without_path(), "https://www.snipebrowser.com");
  }

  #[test]
  fn webapp() {
    assert_eq!(ARTCRAFT_WEBAPP.https_link_without_path(), "https://app.snipebrowser.com");
    assert_eq!(ARTCRAFT_WEBAPP_NEW.https_link_without_path(), "https://app-new.snipebrowser.com");
  }

  #[test]
  fn desktop() {
    assert_eq!(ARTCRAFT_DESKTOP.bare_domain(), "desktop.snipebrowser.com");
    assert_eq!(ARTCRAFT_DESKTOP.https_link_without_path(), "https://desktop.snipebrowser.com");
    assert_eq!(ARTCRAFT_DESKTOP.https_link_with_root_path(), "https://desktop.snipebrowser.com/");
  }

  #[test]
  fn api() {
    assert_eq!(ARTCRAFT_API.https_link_without_path(), "https://api.snipebrowser.com");
  }

  #[test]
  fn two_d_and_three_d() {
    assert_eq!(ARTCRAFT_2D.https_link_without_path(), "https://2d.snipebrowser.com");
    assert_eq!(ARTCRAFT_3D.https_link_without_path(), "https://3d.snipebrowser.com");
  }

  #[test]
  fn artcraft_ai() {
    assert_eq!(ARTCRAFT_AI.https_link_without_path(), "https://artcraft.invalid");
    assert_eq!(ARTCRAFT_AI_WWW.https_link_without_path(), "https://www.artcraft.invalid");
  }

  #[cfg(feature = "url")]
  #[test]
  fn desktop_url() {
    assert_eq!(ARTCRAFT_DESKTOP.https_url().as_str(), "https://desktop.snipebrowser.com/");
  }
}
