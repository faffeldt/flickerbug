use flickerbug::store::{Error, Store};

const RED: &str = r##"
width = 1
height = 1
duration_ms = 100
layers = [{ name = "red", code = "rgb(1.0, 0.0, 0.0)" }]
"##;

#[test]
fn a_change_based_on_an_old_revision_is_refused() {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(dir.path()).unwrap();
    let first = store.write("a", RED, None).unwrap();
    assert_eq!(store.write("a", RED, None), Err(Error::Conflict));

    let by_agent = RED.replace("red", "changed");
    store.write("a", &by_agent, Some(&first)).unwrap();
    assert_eq!(store.write("a", RED, Some(&first)), Err(Error::Conflict));
    assert_eq!(store.read("a").unwrap().text, by_agent);
}

#[test]
fn an_invalid_animation_does_not_replace_a_valid_one() {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(dir.path()).unwrap();
    let revision = store.write("a", RED, None).unwrap();
    let broken = RED.replace("rgb(1.0", "rgb(1");
    assert!(matches!(
        store.write("a", &broken, Some(&revision)),
        Err(Error::Invalid(_))
    ));
    assert_eq!(store.read("a").unwrap().text, RED);
}

#[test]
fn names_cannot_leave_the_directory() {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(dir.path().join("inner")).unwrap();
    assert!(matches!(
        store.write("../a", RED, None),
        Err(Error::Invalid(_))
    ));
    assert!(matches!(store.read("/etc/passwd"), Err(Error::Invalid(_))));
}
