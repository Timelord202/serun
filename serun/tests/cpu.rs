use serun::emulator::Emulator;

#[test]
fn official_only() {
    let mut emulator = Emulator::new("./tests/data/01-basics.nes");
    //emulator.execute_instruction();
}