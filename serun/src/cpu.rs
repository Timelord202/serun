use crate::memory::Memory;
use crate::opcodes::{AddressingMode, CPU_OPCODES, Instruction, Opcode};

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
pub struct Cpu<'a> {
    pub register_a: u8,
    pub register_x: u8,
    pub register_y: u8,
    pub sp: u8,
    pub pc: u16,
    pub status: u8,
    curr_instr: Option<&'a Instruction>,
}

impl Cpu<'_> {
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

    fn get_operand_address(&mut self, bus: &mut impl Memory) -> u16 {
        let instruction = self.curr_instr.unwrap();
        let mode = &instruction.addressing_mode;
        // PC points to opcode after current instruction, need to subtract length of
        // current instruction and add 1 to get the correct address
        let oper_addr = self.pc.wrapping_sub(instruction.bytes as u16 - 1);

        match mode {
            AddressingMode::Immediate => oper_addr,

            AddressingMode::ZeroPage => bus.read(oper_addr) as u16,

            AddressingMode::Absolute => bus.read_u16(oper_addr),

            AddressingMode::ZeroPage_X => {
                let pos = bus.read(oper_addr);
                pos.wrapping_add(self.register_x) as u16
            }

            AddressingMode::ZeroPage_Y => {
                let pos = bus.read(oper_addr);
                pos.wrapping_add(self.register_y) as u16
            }

            AddressingMode::Absolute_X => {
                let base = bus.read_u16(oper_addr);
                base.wrapping_add(self.register_x as u16)
            }

            AddressingMode::Absolute_Y => {
                let base = bus.read_u16(oper_addr);
                base.wrapping_add(self.register_y as u16)
            }

            AddressingMode::Indirect => {
                let operand_address = bus.read_u16(oper_addr);

                if operand_address & 0xFF == 0xFF {
                    return bus.read_u16_jmp_bug(operand_address);
                }
                bus.read_u16(operand_address)
            }

            AddressingMode::Indirect_X => {
                let base = bus.read(oper_addr);
                let ptr = base.wrapping_add(self.register_x);
                let lo = bus.read(ptr as u16);
                let hi = bus.read(ptr.wrapping_add(1) as u16);
                (hi as u16) << 8 | (lo as u16)
            }

            AddressingMode::Indirect_Y => {
                let base = bus.read(oper_addr);
                let lo = bus.read(base as u16);
                let hi = bus.read(base.wrapping_add(1) as u16);
                let deref_base = (hi as u16) << 8 | (lo as u16);
                deref_base.wrapping_add(self.register_y as u16)
            }

            AddressingMode::Relative => {
                let displacement = bus.read(oper_addr) as i8;
                // TODO: Add instr length instead of just 2
                self.pc.wrapping_add_signed(displacement as i16)
            }

            _ => {
                panic!("addressing mode {mode:?} is not supported");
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

    fn get_operand(&mut self, bus: &mut impl Memory) -> u8 {
        let operand_address = self.get_operand_address(bus);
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
        self.curr_instr = instruction;
        let instruction = instruction
            .unwrap_or_else(|| panic!("Failed to retrieve instruction: {:x}", instruction_hex));
        self.pc = self.pc.wrapping_add(instruction.bytes as u16);

        match &instruction.opcode {
            Opcode::ADC => self.adc(bus),
            Opcode::AND => self.and(bus),
            Opcode::ASL => self.asl(bus),
            Opcode::BCC => self.bcc(bus),
            Opcode::BCS => self.bcs(bus),
            Opcode::BEQ => self.beq(bus),
            Opcode::BIT => self.bit(bus),
            Opcode::BMI => self.bmi(bus),
            Opcode::BNE => self.bne(bus),
            Opcode::BPL => self.bpl(bus),
            Opcode::BRK => self.brk(bus),
            Opcode::BVC => self.bvc(bus),
            Opcode::BVS => self.bvs(bus),
            Opcode::CLC => self.clc(),
            Opcode::CLD => self.cld(),
            Opcode::CLI => self.cli(),
            Opcode::CLV => self.clv(),
            Opcode::CMP => self.cmp(bus),
            Opcode::CPX => self.cpx(bus),
            Opcode::CPY => self.cpy(bus),
            Opcode::DEC => self.dec(bus),
            Opcode::DEX => self.dex(),
            Opcode::DEY => self.dey(),
            Opcode::EOR => self.eor(bus),
            Opcode::INC => self.inc(bus),
            Opcode::INX => self.inx(),
            Opcode::INY => self.iny(),
            Opcode::JMP => self.jmp(bus),
            Opcode::JSR => self.jsr(bus),
            Opcode::LDA => self.lda(bus),
            Opcode::LDX => self.ldx(bus),
            Opcode::LDY => self.ldy(bus),
            Opcode::LSR => self.lsr(bus),
            Opcode::NOP => {}
            Opcode::ORA => self.ora(bus),
            Opcode::PHA => self.pha(bus),
            Opcode::PHP => self.php(bus),
            Opcode::PLA => self.pla(bus),
            Opcode::PLP => self.plp(bus),
            Opcode::ROL => self.rol(bus),
            Opcode::ROR => self.ror(bus),
            Opcode::RTI => self.rti(bus),
            Opcode::RTS => self.rts(bus),
            Opcode::SBC => self.sbc(bus),
            Opcode::SEC => self.sec(),
            Opcode::SED => self.sed(),
            Opcode::SEI => self.sei(),
            Opcode::STA => self.sta(bus),
            Opcode::STX => self.stx(bus),
            Opcode::STY => self.sty(bus),
            Opcode::TAX => self.tax(),
            Opcode::TAY => self.tay(),
            Opcode::TSX => self.tsx(),
            Opcode::TXA => self.txa(),
            Opcode::TXS => self.txs(),
            Opcode::TYA => self.tya(),
        }
    }
}
