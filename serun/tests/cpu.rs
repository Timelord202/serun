use serun::emulator::Emulator;
use std::path::PathBuf;
use serun::memory::Bus;

#[test]
fn basics() {
    let path = PathBuf::from("../test_roms/01-basics.nes");
    let mut emulator = Emulator::<Bus>::new(path);
    emulator.execute_test();
}

#[test]
fn branches() {
    let path = PathBuf::from("../test_roms/10-branches.nes");
    let mut emulator = Emulator::<Bus>::new(path);
    emulator.execute_test();
}

#[test]
fn stack() {
    let path = PathBuf::from("../test_roms/11-stack.nes");
    let mut emulator = Emulator::<Bus>::new(path);
    emulator.execute_test();
}

#[test]
fn jmp_jsr() {
    let path = PathBuf::from("../test_roms/12-jmp_jsr.nes");
    let mut emulator = Emulator::<Bus>::new(path);
    emulator.execute_test();
}