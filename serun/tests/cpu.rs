use serun::emulator::Emulator;
use std::path::PathBuf;

#[test]
fn basics() {
    let path = PathBuf::from("../tests/01-basics.nes");
    let mut emulator = Emulator::new(path);
    emulator.execute_test();
}
