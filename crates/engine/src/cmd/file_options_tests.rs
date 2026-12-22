// SPDX-FileCopyrightText: MailCraft contributors
// SPDX-License-Identifier: MIT OR Apache-2.0
//! File › Options `dragOutMax`: the most messages one drag out of the window writes, 20 by
//! default and kept in range wherever the settings file came from.

use serde_json::json;

use crate::{Prefs, Session};

fn session() -> Session {
    let now = 1_800_000_000;
    Session::at(crate::sample::mailbox(now, 0), now, 0)
}

#[test]
fn the_drag_out_limit_is_an_option_in_range() {
    let mut s = session();
    assert_eq!(s.prefs.drag_out_max(), 20, "twenty unless changed");
    let reply = s.run("file.options", &json!({})).unwrap();
    assert_eq!(reply["dragOutMax"], json!(20));
    let reply = s.run("file.options", &json!({"dragOutMax": 50})).unwrap();
    assert_eq!(reply["dragOutMax"], json!(50));
    assert_eq!(s.prefs.drag_out_max(), 50);
    // A number past the range is held to it, not refused.
    let reply = s.run("file.options", &json!({"dragOutMax": 0})).unwrap();
    assert_eq!(reply["dragOutMax"], json!(1));
    let reply = s.run("file.options", &json!({"dragOutMax": 99999})).unwrap();
    assert_eq!(reply["dragOutMax"], json!(1000));
    assert_eq!(s.prefs.drag_out_max(), 1000);
}

#[test]
fn a_settings_file_without_the_limit_reads_twenty_and_one_out_of_range_stays_in_range() {
    // An old settings file without the option: the default, 20.
    let old: Prefs = serde_json::from_value(json!({"markReadOnOpen": true})).unwrap();
    assert_eq!(old.drag_out_max(), 20);
    // A settings file saying anything: kept in range when read.
    let wild: Prefs = serde_json::from_value(json!({"dragOutMax": 999999})).unwrap();
    assert_eq!(wild.drag_out_max(), 1000);
    let none: Prefs = serde_json::from_value(json!({"dragOutMax": 0})).unwrap();
    assert_eq!(none.drag_out_max(), 1);
    let many: Prefs = serde_json::from_value(json!({"dragOutMax": 35})).unwrap();
    assert_eq!(many.drag_out_max(), 35);
}
