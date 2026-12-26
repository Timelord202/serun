use serun::emulator::Emulator;
use serun::memory::Bus;
use std::path::PathBuf;

#[test]
fn basics() {
    let path = PathBuf::from("../test_roms/cpu/01-basics.nes");
    let mut emulator = Emulator::<Bus>::new(path);
    emulator.execute_test();
}

#[test]
fn branches() {
    let path = PathBuf::from("../test_roms/cpu/10-branches.nes");
    let mut emulator = Emulator::<Bus>::new(path);
    emulator.execute_test();
}

#[test]
fn stack() {
    let path = PathBuf::from("../test_roms/cpu/11-stack.nes");
    let mut emulator = Emulator::<Bus>::new(path);
    emulator.execute_test();
}

#[test]
fn jmp_jsr() {
    let path = PathBuf::from("../test_roms/cpu/12-jmp_jsr.nes");
    let mut emulator = Emulator::<Bus>::new(path);
    emulator.execute_test();
}

#[test]
fn rts() {
    let path = PathBuf::from("../test_roms/cpu/13-rts.nes");
    let mut emulator = Emulator::<Bus>::new(path);
    emulator.execute_test();
}

#[test]
fn rti() {
    let path = PathBuf::from("../test_roms/cpu/14-rti.nes");
    let mut emulator = Emulator::<Bus>::new(path);
    emulator.execute_test();
}

#[test]
fn brk() {
    let path = PathBuf::from("../test_roms/cpu/15-brk.nes");
    let mut emulator = Emulator::<Bus>::new(path);
    emulator.execute_test();
}

#[test]
fn special() {
    let path = PathBuf::from("../test_roms/cpu/16-special.nes");
    let mut emulator = Emulator::<Bus>::new(path);
    emulator.execute_test();
}
