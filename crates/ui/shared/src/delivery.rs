/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/15 13:00:41.391504
+ Revised: 	2026/12/15 13:00:41.391504
*/

//! Handing a finished file over (`timtapper_share_sheet::deliver`): the share sheet on Android, a save dialog on
//! Windows, a download on the web. Every screen that hands a file over takes this path, so the notices match.

use timtapper_share_sheet::{Delivery, SharedFile, deliver};

use crate::Reporter;

/// Hands `made` over as `name` of type `mime`, and tells the outcome through `reporter`: "Saved", or why the file
/// couldn't be handed over. A file shared on, or a sheet cancelled, says nothing. `made` is the file's bytes, or the
/// translated sentence that says why they couldn't be made, which is shown as it is.
pub async fn hand_over(reporter: Reporter, name: &str, mime: &str, made: Result<Vec<u8>, String>) {
    let bytes = match made {
        Ok(bytes) => bytes,
        Err(sentence) => return reporter.tell_text(&sentence),
    };
    match deliver(SharedFile {
        name,
        mime,
        bytes: &bytes,
    })
    .await
    {
        Ok(Delivery::Saved) => reporter.info("Saved"),
        Ok(Delivery::Shared | Delivery::Cancelled) => {}
        Err(error) => {
            tracing::error!(reason = %error.reason, file = name, "file not handed over");
            reporter.tell_text(&reporter.filled(
                "Could not share or save the file ({error})",
                &[("error", &error.reason)],
            ));
        }
    }
}
