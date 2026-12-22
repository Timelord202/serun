use crate::cartridge::Cartidge;
use crate::cpu::Cpu;
use crate::memory::Bus;
use std::path::PathBuf;

pub struct Emulator {
    pub cpu: Cpu,
    pub bus: Bus,
}

impl Emulator {
    pub fn new(path: PathBuf) -> Self {
        let mut cpu: Cpu = Default::default();
        let mut bus: Bus = Default::default();
        let cart = Cartidge::from_path(path).expect("Failed to load cartridged");

        cpu.load_program(cart.prg_rom, &mut bus);
        Emulator { cpu, bus }
    }

    pub fn execute_instruction(&mut self) {
        self.cpu.execute_instruction(&mut self.bus);
    }

    pub fn execute_test(&mut self) {

    }
}
