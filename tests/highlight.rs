//! Runs the tests of the code colours in the editor. Needs Node.

use std::process::Command;

#[test]
fn colors_code_in_the_editor() {
    let status = Command::new("node").arg("tests/highlight.mjs").status();
    assert!(status.expect("node is installed").success());
}
