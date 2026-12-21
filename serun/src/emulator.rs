use crate::cpu::Cpu;
use crate::memory::Bus;
use crate::cartridge::Cartidge;
use std::path::PathBuf;

pub struct Emulator<'a> {
    pub cpu: Cpu<'a>,
    pub bus: Bus
}

impl Emulator<'_> {
    pub fn new(file_path: &str) -> Self {
        let mut cpu: Cpu<'_> = Default::default();
        let mut bus: Bus = Default::default();
        let path = PathBuf::from(file_path);
        let cart = Cartidge::from_path(path).expect("Failed to load cartridged");
        
        cpu.load_program(cart.prg_rom, &mut bus);
        Emulator { cpu, bus }
    }

    fn execute_instruction(&mut self) {
        self.cpu.execute_instruction(&mut self.bus);
    }

    pub fn execute_test(&mut self) {
        
    }
}