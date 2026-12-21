/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 19:51:10.711014
+ Revised: 	2026/12/21 22:27:01.774565
*/

//! The notices commands (for the live TCG+ checks): `notices` (the system notices recorded so far, oldest first, with
//! their channel, title and text); `notice_real {on}` (post them to the platform's own notifications, or record them
//! again); `front {on}` (true or false: whether the app counts as in front; null: the page answers again);
//! `permission_asks` (how many times the notification permission was asked for). `reset` forgets all of it.

use serde_json::{Value, json};
use timtapper_platform_notify as notify;
use timtapper_ui_tcg_plus::set_front;

/// Answers a notices command; the command's name is its `cmd`.
pub fn run(command: &Value) -> Result<Value, String> {
    match command.get("cmd").and_then(Value::as_str).unwrap_or_default() {
        "notices" => Ok(Value::Array(notices())),
        "notice_real" => {
            let on = command.get("on").and_then(Value::as_bool).unwrap_or(true);
            let delivery = if on {
                notify::Delivery::Real
            } else {
                notify::Delivery::Recorded
            };
            notify::set_delivery(delivery);
            Ok(Value::Null)
        }
        "front" => {
            set_front(command.get("on").and_then(Value::as_bool));
            Ok(Value::Null)
        }
        "permission_asks" => Ok(json!(notify::asks())),
        other => Err(format!("unknown notices command {other:?}")),
    }
}

/// The recorded notices as the tests read them.
fn notices() -> Vec<Value> {
    notify::notices()
        .into_iter()
        .map(|notice| json!({"channel": notice.channel, "title": notice.title, "body": notice.body}))
        .collect()
}

/// Forgets the recorded notices, the permission requests, the platform switch and the in-front answer.
pub fn forget() {
    notify::forget();
    set_front(None);
}
