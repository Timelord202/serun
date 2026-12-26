use crate::memory::Memory;
use crate::opcodes::{AddressingMode, CPU_OPCODES, Opcode};

pub mod instructions;

const SP_BASE_ADDR: u16 = 0x0100;
const SP_INITIAL_ADDR: u8 = 0xFD;

pub enum StatusFlag {
    C,
    Z,
    I,
    D,
    B,
    V,
    N,
    Unused,
}

#[derive(Default)]
pub struct Cpu {
    pub register_a: u8,
    pub register_x: u8,
    pub register_y: u8,
    pub sp: u8,
    pub pc: u16,
    pub status: u8,
}

impl Cpu {
    pub fn reset(&mut self, bus: &mut impl Memory) {
        self.register_a = 0;
        self.register_x = 0;
        self.status = 0;
        self.sp = SP_INITIAL_ADDR;
        self.pc = bus.read_u16(0xFFFC);
    }

    pub fn load_program(&mut self, program: Vec<u8>, bus: &mut impl Memory) {
        bus.load(program);
        self.reset(bus);
    }

    pub fn get_operand_address(
        &mut self,
        bus: &mut impl Memory,
        addr_mode: &AddressingMode,
        operand_ptr: u16,
    ) -> u16 {
        match addr_mode {
            AddressingMode::Immediate => operand_ptr,

            AddressingMode::ZeroPage => bus.read(operand_ptr) as u16,

            AddressingMode::Absolute => bus.read_u16(operand_ptr),

            AddressingMode::ZeroPage_X => {
                let pos = bus.read(operand_ptr);
                pos.wrapping_add(self.register_x) as u16
            }

            AddressingMode::ZeroPage_Y => {
                let pos = bus.read(operand_ptr);
                pos.wrapping_add(self.register_y) as u16
            }

            AddressingMode::Absolute_X => {
                let base = bus.read_u16(operand_ptr);
                base.wrapping_add(self.register_x as u16)
            }

            AddressingMode::Absolute_Y => {
                let base = bus.read_u16(operand_ptr);
                base.wrapping_add(self.register_y as u16)
            }

            AddressingMode::Indirect => {
                let operand_address = bus.read_u16(operand_ptr);

                if operand_address & 0xFF == 0xFF {
                    return bus.read_u16_jmp_bug(operand_address);
                }
                bus.read_u16(operand_address)
            }

            AddressingMode::Indirect_X => {
                let base = bus.read(operand_ptr);
                let ptr = base.wrapping_add(self.register_x);
                let lo = bus.read(ptr as u16);
                let hi = bus.read(ptr.wrapping_add(1) as u16);
                (hi as u16) << 8 | (lo as u16)
            }

            AddressingMode::Indirect_Y => {
                let base = bus.read(operand_ptr);
                let lo = bus.read(base as u16);
                let hi = bus.read(base.wrapping_add(1) as u16);
                let deref_base = (hi as u16) << 8 | (lo as u16);
                deref_base.wrapping_add(self.register_y as u16)
            }

            AddressingMode::Relative => {
                let displacement = bus.read(operand_ptr) as i8;
                self.pc.wrapping_add_signed(displacement as i16)
            }

            _ => {
                panic!("addressing mode {addr_mode:?} is not supported");
            }
        }
    }

    fn update_zero_and_negative_flags(&mut self, result: u8) {
        if result == 0 {
            self.set_status_flag(StatusFlag::Z);
        } else {
            self.clear_status_flag(StatusFlag::Z);
        }

        if result & 0b1000_0000 != 0 {
            self.set_status_flag(StatusFlag::N);
        } else {
            self.clear_status_flag(StatusFlag::N);
        }
    }

    pub fn get_operand(
        &mut self,
        bus: &mut impl Memory,
        addr_mode: &AddressingMode,
        operand_ptr: u16,
    ) -> u8 {
        let operand_address = self.get_operand_address(bus, addr_mode, operand_ptr);
        bus.read(operand_address)
    }

    pub fn push_stack(&mut self, value: u8, bus: &mut impl Memory) {
        bus.write(SP_BASE_ADDR + u16::from(self.sp), value);
        self.sp = self.sp.wrapping_sub(1);
    }

    pub fn push_stack_u16(&mut self, value: u16, bus: &mut impl Memory) {
        let hi = (value >> 8) as u8;
        let lo = (value & 0xFF) as u8;
        self.push_stack(hi, bus);
        self.push_stack(lo, bus);
    }

    pub fn pop_stack(&mut self, bus: &mut impl Memory) -> u8 {
        self.sp = self.sp.wrapping_add(1);
        bus.read(SP_BASE_ADDR + u16::from(self.sp))
    }

    pub fn pop_stack_u16(&mut self, bus: &mut impl Memory) -> u16 {
        let lo = self.pop_stack(bus) as u16;
        let hi = self.pop_stack(bus) as u16;
        hi << 8 | lo
    }

    pub fn get_status_flag(&mut self, flag: StatusFlag) -> u8 {
        match flag {
            StatusFlag::C => self.status & 0b0000_0001,
            StatusFlag::Z => (self.status & 0b0000_0010) >> 1,
            StatusFlag::I => (self.status & 0b0000_0100) >> 2,
            StatusFlag::D => (self.status & 0b0000_1000) >> 3,
            StatusFlag::B => (self.status & 0b0001_0000) >> 4,
            StatusFlag::Unused => (self.status & 0b0010_0000) >> 5,
            StatusFlag::V => (self.status & 0b0100_0000) >> 6,
            StatusFlag::N => (self.status & 0b1000_0000) >> 7,
        }
    }

    pub fn set_status_flag(&mut self, flag: StatusFlag) {
        match flag {
            StatusFlag::C => self.status |= 0b0000_0001,
            StatusFlag::Z => self.status |= 0b0000_0010,
            StatusFlag::I => self.status |= 0b0000_0100,
            StatusFlag::D => self.status |= 0b0000_1000,
            StatusFlag::B => self.status |= 0b0001_0000,
            StatusFlag::Unused => self.status |= 0b0010_0000,
            StatusFlag::V => self.status |= 0b0100_0000,
            StatusFlag::N => self.status |= 0b1000_0000,
        };
    }

    pub fn clear_status_flag(&mut self, flag: StatusFlag) {
        match flag {
            StatusFlag::C => self.status &= 0b1111_1110,
            StatusFlag::Z => self.status &= 0b1111_1101,
            StatusFlag::I => self.status &= 0b1111_1011,
            StatusFlag::D => self.status &= 0b1111_0111,
            StatusFlag::B => self.status &= 0b1110_1111,
            StatusFlag::Unused => self.status &= 0b1101_1111,
            StatusFlag::V => self.status &= 0b1011_1111,
            StatusFlag::N => self.status &= 0b0111_1111,
        };
    }

    pub fn execute_instruction(&mut self, bus: &mut impl Memory) {
        let instruction_hex = bus.read(self.pc);
        let instruction = CPU_OPCODES.get(&instruction_hex);
        let instruction = instruction
            .unwrap_or_else(|| panic!("Failed to retrieve instruction: {:x}", instruction_hex));
        let operand_ptr = self.pc.wrapping_add(1);
        let addr_mode = &instruction.addressing_mode;
        self.pc = self.pc.wrapping_add(instruction.bytes as u16);

        match &instruction.opcode {
            Opcode::ADC => self.adc(bus, addr_mode, operand_ptr),
            Opcode::AND => self.and(bus, addr_mode, operand_ptr),
            Opcode::ASL => self.asl(bus, addr_mode, operand_ptr),
            Opcode::BCC => self.bcc(bus, addr_mode, operand_ptr),
            Opcode::BCS => self.bcs(bus, addr_mode, operand_ptr),
            Opcode::BEQ => self.beq(bus, addr_mode, operand_ptr),
            Opcode::BIT => self.bit(bus, addr_mode, operand_ptr),
            Opcode::BMI => self.bmi(bus, addr_mode, operand_ptr),
            Opcode::BNE => self.bne(bus, addr_mode, operand_ptr),
            Opcode::BPL => self.bpl(bus, addr_mode, operand_ptr),
            Opcode::BRK => self.brk(bus),
            Opcode::BVC => self.bvc(bus, addr_mode, operand_ptr),
            Opcode::BVS => self.bvs(bus, addr_mode, operand_ptr),
            Opcode::CLC => self.clc(),
            Opcode::CLD => self.cld(),
            Opcode::CLI => self.cli(),
            Opcode::CLV => self.clv(),
            Opcode::CMP => self.cmp(bus, addr_mode, operand_ptr),
            Opcode::CPX => self.cpx(bus, addr_mode, operand_ptr),
            Opcode::CPY => self.cpy(bus, addr_mode, operand_ptr),
            Opcode::DEC => self.dec(bus, addr_mode, operand_ptr),
            Opcode::DEX => self.dex(),
            Opcode::DEY => self.dey(),
            Opcode::EOR => self.eor(bus, addr_mode, operand_ptr),
            Opcode::INC => self.inc(bus, addr_mode, operand_ptr),
            Opcode::INX => self.inx(),
            Opcode::INY => self.iny(),
            Opcode::JMP => self.jmp(bus, addr_mode, operand_ptr),
            Opcode::JSR => self.jsr(bus, addr_mode, operand_ptr),
            Opcode::LDA => self.lda(bus, addr_mode, operand_ptr),
            Opcode::LDX => self.ldx(bus, addr_mode, operand_ptr),
            Opcode::LDY => self.ldy(bus, addr_mode, operand_ptr),
            Opcode::LSR => self.lsr(bus, addr_mode, operand_ptr),
            Opcode::NOP => {}
            Opcode::ORA => self.ora(bus, addr_mode, operand_ptr),
            Opcode::PHA => self.pha(bus),
            Opcode::PHP => self.php(bus),
            Opcode::PLA => self.pla(bus),
            Opcode::PLP => self.plp(bus),
            Opcode::ROL => self.rol(bus, addr_mode, operand_ptr),
            Opcode::ROR => self.ror(bus, addr_mode, operand_ptr),
            Opcode::RTI => self.rti(bus),
            Opcode::RTS => self.rts(bus),
            Opcode::SBC => self.sbc(bus, addr_mode, operand_ptr),
            Opcode::SEC => self.sec(),
            Opcode::SED => self.sed(),
            Opcode::SEI => self.sei(),
            Opcode::STA => self.sta(bus, addr_mode, operand_ptr),
            Opcode::STX => self.stx(bus, addr_mode, operand_ptr),
            Opcode::STY => self.sty(bus, addr_mode, operand_ptr),
            Opcode::TAX => self.tax(),
            Opcode::TAY => self.tay(),
            Opcode::TSX => self.tsx(),
            Opcode::TXA => self.txa(),
            Opcode::TXS => self.txs(),
            Opcode::TYA => self.tya(),
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::emulator::Emulator;
    use crate::memory::Bus;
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
}