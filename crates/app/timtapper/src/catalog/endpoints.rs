/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/15 12:42:13.340515
+ Revised: 	2026/12/20 17:15:13.448663
*/

//! Where the leader catalogue is fetched from: the real sites, or a driven build's closed local address.

use timtapper_catalog_fetch::{Endpoints, HttpSource};

/// The address a driven build asks instead of the real sites: this machine's port 1, closed, so a check and "Update
/// leaders" fail as offline ones do. The rendered tests read it from the log to prove nothing else was asked.
const DRIVEN_BASE: &str = "http://127.0.0.1:1";

/// The catalogue's web source, which a driven build (feature `test-driver`) points at [`DRIVEN_BASE`].
pub(super) fn source() -> Result<HttpSource, String> {
    HttpSource::new(endpoints()).map_err(|e| e.to_string())
}

fn endpoints() -> Endpoints {
    if !cfg!(feature = "test-driver") {
        return Endpoints::default();
    }
    tracing::info!("driven build: the leader sources are at {DRIVEN_BASE} (closed), no other address is asked");
    Endpoints {
        api: format!("{DRIVEN_BASE}/api"),
        sets_page: format!("{DRIVEN_BASE}/sets"),
        image: format!("{DRIVEN_BASE}/image/{{code}}"),
        official: format!("{DRIVEN_BASE}/official.json"),
        official_portrait: format!("{DRIVEN_BASE}/official/{{code}}.webp"),
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    #[cfg(feature = "test-driver")]
    use super::DRIVEN_BASE;
    use super::endpoints;

    #[cfg(not(feature = "test-driver"))]
    #[test]
    fn a_build_without_the_driver_asks_the_real_sites() {
        assert!(endpoints().api.starts_with("https://optcgapi.com"));
    }

    #[cfg(feature = "test-driver")]
    #[test]
    fn a_driven_build_asks_only_the_closed_local_address() {
        let endpoints = endpoints();
        assert!(endpoints.api.starts_with(DRIVEN_BASE), "{}", endpoints.api);
        assert!(endpoints.sets_page.starts_with(DRIVEN_BASE), "{}", endpoints.sets_page);
        for url in [&endpoints.image, &endpoints.official, &endpoints.official_portrait] {
            assert!(url.starts_with(DRIVEN_BASE), "{url}");
        }
    }
}
