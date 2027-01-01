use std::process::Command;

#[test]
fn help_shows_the_safety_rule() {
    let output = Command::new(env!("CARGO_BIN_EXE_ferrobreach"))
        .arg("--help")
        .output()
        .unwrap();
    assert!(output.status.success());
    let text = String::from_utf8(output.stdout).unwrap();
    assert!(text.contains("written permission"), "{text}");
}
