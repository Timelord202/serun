use crate::cartridge::Cartidge;
use crate::cpu::Cpu;
use crate::memory::Memory;
use std::path::PathBuf;

pub struct Emulator<Mem: Memory> {
    pub cpu: Cpu,
    pub bus: Mem,
}

impl<Mem: Memory + Default> Emulator<Mem> {
    pub fn new(path: PathBuf) -> Self {
        let mut cpu: Cpu = Default::default();
        let mut bus = Mem::default();
        let cart = Cartidge::from_path(path).expect("Failed to load cartridged");

        cpu.load_program(cart.prg_rom, &mut bus);
        Emulator { cpu, bus }
    }

    pub fn execute_instruction(&mut self) {
        self.cpu.execute_instruction(&mut self.bus);
    }

    pub fn execute_test(&mut self) {
        let mut test_status;

        loop {
            self.execute_instruction();

            test_status = self.bus.read(0x6000);
            let is_signature_valid = self.bus.read(0x6001) == 0xDE
                && self.bus.read(0x6002) == 0xB0
                && self.bus.read(0x6003) == 0x61;

            if is_signature_valid && test_status < 0x80 {
                break;
            }
        }

        let fail_message: String = (0x6004..=0xFFFF)
            .map(|byte| self.bus.read(byte))
            .take_while(|&c| c != 0)
            .map(|c| char::from(c))
            .collect();

        assert_eq!(test_status, 0, "\n\nMessage from rom:\n\n{}", fail_message);
    }
}
