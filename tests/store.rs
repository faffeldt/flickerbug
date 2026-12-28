use flickerbug::store::{Error, Store};

const RED: &str = "fn main() { /* red */ }";

#[test]
fn a_change_based_on_an_old_revision_is_refused() {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(dir.path()).unwrap();
    let first = store.write("a", RED, None).unwrap();
    assert_eq!(store.write("a", RED, None), Err(Error::Conflict));

    let by_agent = RED.replace("red", "blue");
    store.write("a", &by_agent, Some(&first)).unwrap();
    assert_eq!(store.write("a", RED, Some(&first)), Err(Error::Conflict));
    assert_eq!(store.read("a").unwrap().code, by_agent);
    assert_eq!(store.list().unwrap(), ["a"]);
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
