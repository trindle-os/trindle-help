//! Help rereads which desktop is chosen when the settings file changes.

use super::*;
use crate::toolkit::bus::testing::until;
use std::path::PathBuf;

fn folder(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("trindle-help-style-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// Which desktop a settings file at `conf` chooses, read as Help reads its own.
fn chosen(conf: PathBuf) -> impl Fn() -> bool {
    move || pages::bar_chosen(&trindle_toolkit::common::files::read_env(&conf).get("ring_style").cloned().unwrap_or_default())
}

#[test]
fn a_change_in_the_settings_file_is_read_again() {
    let dir = folder("reread");
    let conf = dir.join("trindle.conf");
    std::fs::write(&conf, "ring_style=ring\n").unwrap();
    let events = Loop::new();
    let told: Rc<RefCell<Vec<bool>>> = Rc::new(RefCell::new(Vec::new()));
    let t = told.clone();
    let _live = watch_style(&events, &conf, chosen(conf.clone()), move |bar| t.borrow_mut().push(bar)).expect("the folder is watched");

    std::fs::write(&conf, "ring_style=bar\n").unwrap();
    let t = told.clone();
    assert!(until(&events, move || t.borrow().contains(&true)));
    assert!(!told.borrow().is_empty());

    std::fs::write(&conf, "language=de\n").unwrap();
    let t = told.clone();
    assert!(until(&events, move || t.borrow().last() == Some(&false)), "a file without the setting is the ring");
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_settings_file_made_by_moving_a_new_one_over_it_is_read_too() {
    let dir = folder("moved");
    let conf = dir.join("trindle.conf");
    std::fs::write(&conf, "ring_style=ring\n").unwrap();
    let events = Loop::new();
    let told: Rc<RefCell<Vec<bool>>> = Rc::new(RefCell::new(Vec::new()));
    let t = told.clone();
    let _live = watch_style(&events, &conf, chosen(conf.clone()), move |bar| t.borrow_mut().push(bar)).unwrap();
    std::fs::write(dir.join("trindle.conf.new"), "ring_style=bar\n").unwrap();
    std::fs::rename(dir.join("trindle.conf.new"), &conf).unwrap();
    let t = told.clone();
    assert!(until(&events, move || t.borrow().last() == Some(&true)));
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_settings_file_in_no_folder_is_watched_by_nothing() {
    let events = Loop::new();
    assert!(watch_style(&events, std::path::Path::new("/nonexistent-trindle-help/trindle.conf"), || false, |_| {}).is_none());
}
