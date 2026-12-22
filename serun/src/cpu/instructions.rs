use crate::cpu::{Cpu, StatusFlag};
use crate::memory::Memory;
use crate::opcodes::AddressingMode;

// See https://www.nesdev.org/wiki/Instruction_reference for explanation of instructions
impl Cpu {
    // Helper function for adc and sbc
    fn update_czvn_flags(&mut self, result: u16, operand: u16, acc: u16) {
        if result > 0xFF {
            self.set_status_flag(StatusFlag::C);
        } else {
            self.clear_status_flag(StatusFlag::C);
        }

        if ((result ^ acc) & (result ^ operand) & 0x80) != 0 {
            self.set_status_flag(StatusFlag::V);
        } else {
            self.clear_status_flag(StatusFlag::V);
        }

        self.register_a = result as u8;
        self.update_zero_and_negative_flags(self.register_a);
    }

    pub fn adc(&mut self, bus: &mut impl Memory, addr_mode: &AddressingMode, operand_addr: u16) {
        let acc = self.register_a as u16;
        let operand = self.get_operand(bus, addr_mode, operand_addr) as u16;
        let carry_bit = self.get_status_flag(StatusFlag::C) as u16;
        let result = acc.wrapping_add(operand).wrapping_add(carry_bit);
        self.update_czvn_flags(result, operand, acc);
    }

    pub fn sbc(&mut self, bus: &mut impl Memory, addr_mode: &AddressingMode, operand_addr: u16) {
        let acc = self.register_a as u16;
        let not_operand = !self.get_operand(bus, addr_mode, operand_addr) as u16;
        let carry_bit = self.get_status_flag(StatusFlag::C) as u16;
        let result = acc.wrapping_add(not_operand).wrapping_add(carry_bit);
        self.update_czvn_flags(result, not_operand, acc);
    }

    pub fn and(&mut self, bus: &mut impl Memory, addr_mode: &AddressingMode, operand_addr: u16) {
        self.register_a &= self.get_operand(bus, addr_mode, operand_addr);
        self.update_zero_and_negative_flags(self.register_a);
    }

    pub fn asl(&mut self, bus: &mut impl Memory, addr_mode: &AddressingMode, operand_addr: u16) {
        match addr_mode {
            AddressingMode::Accumulator => {
                let old_bit_seven = (self.register_a & 0b1000_0000) >> 7;
                self.register_a <<= 1;
                self.clear_status_flag(StatusFlag::C);
                self.status |= old_bit_seven;
                self.update_zero_and_negative_flags(self.register_a);
            }
            AddressingMode::ZeroPage
            | AddressingMode::ZeroPage_X
            | AddressingMode::Absolute
            | AddressingMode::Absolute_X => {
                let address = self.get_operand_address(bus, addr_mode, operand_addr);
                let mut operand = self.get_operand(bus, addr_mode, operand_addr);
                let old_bit_seven = (operand & 0b1000_0000) >> 7;
                operand <<= 1;
                self.clear_status_flag(StatusFlag::C);
                self.status |= old_bit_seven;
                bus.write(address, operand);
                self.update_zero_and_negative_flags(operand);
            }
            _ => {}
        }
    }

    pub fn clc(&mut self) {
        self.clear_status_flag(StatusFlag::C);
    }

    pub fn cld(&mut self) {
        self.clear_status_flag(StatusFlag::D);
    }

    pub fn cli(&mut self) {
        self.clear_status_flag(StatusFlag::I);
    }

    pub fn clv(&mut self) {
        self.clear_status_flag(StatusFlag::V);
    }

    // Compare contents of a register to a given value.
    // Used in cmp, cpx and cpy instructions
    fn compare_register(&mut self, register: u8, value: u8) {
        if register >= value {
            self.set_status_flag(StatusFlag::C);
        } else {
            self.clear_status_flag(StatusFlag::C);
        }
        if register == value {
            self.set_status_flag(StatusFlag::Z);
        } else {
            self.clear_status_flag(StatusFlag::Z);
        }

        let result = register.wrapping_sub(value);
        if result & 0b1000_0000 != 0 {
            self.set_status_flag(StatusFlag::N);
        } else {
            self.clear_status_flag(StatusFlag::N);
        }
    }

    pub fn cmp(&mut self, bus: &mut impl Memory, addr_mode: &AddressingMode, operand_addr: u16) {
        let value = self.get_operand(bus, addr_mode, operand_addr);
        self.compare_register(self.register_a, value);
    }

    pub fn cpx(&mut self, bus: &mut impl Memory, addr_mode: &AddressingMode, operand_addr: u16) {
        let value = self.get_operand(bus, addr_mode, operand_addr);
        self.compare_register(self.register_x, value);
    }

    pub fn cpy(&mut self, bus: &mut impl Memory, addr_mode: &AddressingMode, operand_addr: u16) {
        let value = self.get_operand(bus, addr_mode, operand_addr);
        self.compare_register(self.register_y, value);
    }

    pub fn dec(&mut self, bus: &mut impl Memory, addr_mode: &AddressingMode, operand_addr: u16) {
        let address = self.get_operand_address(bus, addr_mode, operand_addr);
        let mem_value = bus.read(address);
        let result = mem_value.wrapping_sub(1);
        bus.write(address, result);
        self.update_zero_and_negative_flags(result);
    }

    pub fn dex(&mut self) {
        self.register_x = self.register_x.wrapping_sub(1);
        self.update_zero_and_negative_flags(self.register_x);
    }

    pub fn dey(&mut self) {
        self.register_y = self.register_y.wrapping_sub(1);
        self.update_zero_and_negative_flags(self.register_y);
    }

    pub fn eor(&mut self, bus: &mut impl Memory, addr_mode: &AddressingMode, operand_addr: u16) {
        self.register_a ^= self.get_operand(bus, addr_mode, operand_addr);
        self.update_zero_and_negative_flags(self.register_a);
    }

    pub fn inc(&mut self, bus: &mut impl Memory, addr_mode: &AddressingMode, operand_addr: u16) {
        let address = self.get_operand_address(bus, addr_mode, operand_addr);
        let mem_value = bus.read(address);
        let result = mem_value.wrapping_add(1);
        bus.write(address, result);
        self.update_zero_and_negative_flags(result);
    }

    pub fn inx(&mut self) {
        self.register_x = self.register_x.wrapping_add(1);
        self.update_zero_and_negative_flags(self.register_x);
    }

    pub fn iny(&mut self) {
        self.register_y = self.register_y.wrapping_add(1);
        self.update_zero_and_negative_flags(self.register_y);
    }

    pub fn lda(&mut self, bus: &mut impl Memory, addr_mode: &AddressingMode, operand_addr: u16) {
        self.register_a = self.get_operand(bus, addr_mode, operand_addr);
        self.update_zero_and_negative_flags(self.register_a);
    }

    pub fn ldx(&mut self, bus: &mut impl Memory, addr_mode: &AddressingMode, operand_addr: u16) {
        self.register_x = self.get_operand(bus, addr_mode, operand_addr);
        self.update_zero_and_negative_flags(self.register_x);
    }

    pub fn ldy(&mut self, bus: &mut impl Memory, addr_mode: &AddressingMode, operand_addr: u16) {
        self.register_y = self.get_operand(bus, addr_mode, operand_addr);
        self.update_zero_and_negative_flags(self.register_y);
    }

    pub fn ora(&mut self, bus: &mut impl Memory, addr_mode: &AddressingMode, operand_addr: u16) {
        self.register_a |= self.get_operand(bus, addr_mode, operand_addr);
        self.update_zero_and_negative_flags(self.register_a);
    }

    pub fn pha(&mut self, bus: &mut impl Memory) {
        self.push_stack(self.register_a, bus);
    }

    pub fn php(&mut self, bus: &mut impl Memory) {
        self.push_stack(self.status | 0b_0011_0000, bus);
    }

    pub fn pla(&mut self, bus: &mut impl Memory) {
        self.register_a = self.pop_stack(bus);
        self.update_zero_and_negative_flags(self.register_a);
    }

    pub fn plp(&mut self, bus: &mut impl Memory) {
        self.status = self.pop_stack(bus);
        self.clear_status_flag(StatusFlag::B);
        self.set_status_flag(StatusFlag::Unused);
    }

    pub fn rti(&mut self, bus: &mut impl Memory) {
        self.status = self.pop_stack(bus);
        self.clear_status_flag(StatusFlag::B);
        self.set_status_flag(StatusFlag::Unused);
        self.pc = self.pop_stack_u16(bus);
    }

    pub fn rts(&mut self, bus: &mut impl Memory) {
        let stack_val = self.pop_stack_u16(bus);
        self.pc = stack_val.wrapping_add(1);
    }

    pub fn sec(&mut self) {
        self.set_status_flag(StatusFlag::C);
    }

    pub fn sed(&mut self) {
        self.set_status_flag(StatusFlag::D);
    }

    pub fn sei(&mut self) {
        self.set_status_flag(StatusFlag::I);
    }

    pub fn sta(&mut self, bus: &mut impl Memory, addr_mode: &AddressingMode, operand_addr: u16) {
        let address = self.get_operand_address(bus, addr_mode, operand_addr);
        bus.write(address, self.register_a);
    }

    pub fn stx(&mut self, bus: &mut impl Memory, addr_mode: &AddressingMode, operand_addr: u16) {
        let address = self.get_operand_address(bus, addr_mode, operand_addr);
        bus.write(address, self.register_x);
    }

    pub fn sty(&mut self, bus: &mut impl Memory, addr_mode: &AddressingMode, operand_addr: u16) {
        let address = self.get_operand_address(bus, addr_mode, operand_addr);
        bus.write(address, self.register_y);
    }

    pub fn tax(&mut self) {
        self.register_x = self.register_a;
        self.update_zero_and_negative_flags(self.register_x);
    }

    pub fn tay(&mut self) {
        self.register_y = self.register_a;
        self.update_zero_and_negative_flags(self.register_y);
    }

    pub fn tsx(&mut self) {
        self.register_x = self.sp;
        self.update_zero_and_negative_flags(self.register_x);
    }

    pub fn txa(&mut self) {
        self.register_a = self.register_x;
        self.update_zero_and_negative_flags(self.register_a);
    }

    pub fn txs(&mut self) {
        self.sp = self.register_x;
    }

    pub fn tya(&mut self) {
        self.register_a = self.register_y;
        self.update_zero_and_negative_flags(self.register_a);
    }

    fn rotate_left(&mut self, mut operand: u8) -> u8 {
        let old_bit_seven = (operand & 0b1000_0000) >> 7;
        operand <<= 1;
        operand |= self.status & 1;
        self.clear_status_flag(StatusFlag::C);
        self.status |= old_bit_seven;
        operand
    }

    pub fn rol(&mut self, bus: &mut impl Memory, addr_mode: &AddressingMode, operand_addr: u16) {
        match addr_mode {
            AddressingMode::Accumulator => {
                self.register_a = self.rotate_left(self.register_a);
                self.update_zero_and_negative_flags(self.register_a);
            }
            AddressingMode::ZeroPage
            | AddressingMode::ZeroPage_X
            | AddressingMode::Absolute
            | AddressingMode::Absolute_X => {
                let address = self.get_operand_address(bus, addr_mode, operand_addr);
                let operand = self.get_operand(bus, addr_mode, operand_addr);
                let rotated_operand = self.rotate_left(operand);
                bus.write(address, rotated_operand);
                self.update_zero_and_negative_flags(rotated_operand);
            }
            _ => {
                panic!("Recieved unexpected address mode while performing rol instruction");
            }
        }
    }

    fn rotate_right(&mut self, mut operand: u8) -> u8 {
        let old_bit_zero = operand & 0b0000_0001;
        operand >>= 1;
        operand |= (self.status & 1) << 7;
        self.clear_status_flag(StatusFlag::C);
        self.status |= old_bit_zero;
        operand
    }

    pub fn ror(&mut self, bus: &mut impl Memory, addr_mode: &AddressingMode, operand_addr: u16) {
        match addr_mode {
            AddressingMode::Accumulator => {
                self.register_a = self.rotate_right(self.register_a);
                self.update_zero_and_negative_flags(self.register_a);
            }
            AddressingMode::ZeroPage
            | AddressingMode::ZeroPage_X
            | AddressingMode::Absolute
            | AddressingMode::Absolute_X => {
                let address = self.get_operand_address(bus, addr_mode, operand_addr);
                let operand = self.get_operand(bus, addr_mode, operand_addr);
                let rotated_operand = self.rotate_right(operand);
                bus.write(address, rotated_operand);
                self.update_zero_and_negative_flags(rotated_operand);
            }
            _ => {
                panic!("Recieved unexpected address mode while performing rol instruction");
            }
        }
    }

    // Helper function for branch instructions
    fn branch(
        &mut self,
        flag: StatusFlag,
        require_flag_is_set: bool,
        bus: &mut impl Memory,
        addr_mode: &AddressingMode,
        operand_addr: u16,
    ) {
        let flag_is_set = self.get_status_flag(flag) == 1;
        let target = self.get_operand_address(bus, addr_mode, operand_addr);

        if flag_is_set == require_flag_is_set {
            self.pc = target;
        }
    }

    pub fn bcc(&mut self, bus: &mut impl Memory, addr_mode: &AddressingMode, operand_addr: u16) {
        self.branch(StatusFlag::C, false, bus, addr_mode, operand_addr);
    }

    pub fn bcs(&mut self, bus: &mut impl Memory, addr_mode: &AddressingMode, operand_addr: u16) {
        self.branch(StatusFlag::C, true, bus, addr_mode, operand_addr);
    }

    pub fn beq(&mut self, bus: &mut impl Memory, addr_mode: &AddressingMode, operand_addr: u16) {
        self.branch(StatusFlag::Z, true, bus, addr_mode, operand_addr);
    }

    pub fn bit(&mut self, bus: &mut impl Memory, addr_mode: &AddressingMode, operand_addr: u16) {
        let operand = self.get_operand(bus, addr_mode, operand_addr);
        let bit_seven = (operand & 0b1000_0000) >> 7;
        let bit_six = (operand & 0b0100_0000) >> 6;
        let result = self.register_a & operand;

        // Set negative flag
        if bit_seven == 1 {
            self.set_status_flag(StatusFlag::N);
        } else {
            self.clear_status_flag(StatusFlag::N);
        }

        // Set overflow flag
        if bit_six == 1 {
            self.set_status_flag(StatusFlag::V);
        } else {
            self.clear_status_flag(StatusFlag::V);
        }

        // Set zero flag
        if result == 0 {
            self.set_status_flag(StatusFlag::Z);
        } else {
            self.clear_status_flag(StatusFlag::Z);
        }
    }

    pub fn bmi(&mut self, bus: &mut impl Memory, addr_mode: &AddressingMode, operand_addr: u16) {
        self.branch(StatusFlag::N, true, bus, addr_mode, operand_addr);
    }

    pub fn bne(&mut self, bus: &mut impl Memory, addr_mode: &AddressingMode, operand_addr: u16) {
        self.branch(StatusFlag::Z, false, bus, addr_mode, operand_addr);
    }

    pub fn bpl(&mut self, bus: &mut impl Memory, addr_mode: &AddressingMode, operand_addr: u16) {
        self.branch(StatusFlag::N, false, bus, addr_mode, operand_addr);
    }

    pub fn brk(&mut self, bus: &mut impl Memory) {
        self.push_stack_u16(self.pc, bus);
        self.push_stack(self.status | 0b0011_0000, bus);
        self.set_status_flag(StatusFlag::I);
        self.pc = bus.read_u16(0xFFFE);
    }

    pub fn bvc(&mut self, bus: &mut impl Memory, addr_mode: &AddressingMode, operand_addr: u16) {
        self.branch(StatusFlag::V, false, bus, addr_mode, operand_addr);
    }

    pub fn bvs(&mut self, bus: &mut impl Memory, addr_mode: &AddressingMode, operand_addr: u16) {
        self.branch(StatusFlag::V, true, bus, addr_mode, operand_addr);
    }

    pub fn jmp(&mut self, bus: &mut impl Memory, addr_mode: &AddressingMode, operand_addr: u16) {
        self.pc = self.get_operand_address(bus, addr_mode, operand_addr);
    }

    pub fn jsr(&mut self, bus: &mut impl Memory, addr_mode: &AddressingMode, operand_addr: u16) {
        self.push_stack_u16(self.pc.wrapping_sub(1), bus);
        self.pc = self.get_operand_address(bus, addr_mode, operand_addr);
    }

    // TODO: This and asl should be more generalized
    pub fn lsr(&mut self, bus: &mut impl Memory, addr_mode: &AddressingMode, operand_addr: u16) {
        match &addr_mode {
            AddressingMode::Accumulator => {
                let old_bit_zero = self.register_a & 1;
                self.register_a >>= 1;
                self.clear_status_flag(StatusFlag::C);
                self.status |= old_bit_zero;
                self.update_zero_and_negative_flags(self.register_a);
            }
            AddressingMode::ZeroPage
            | AddressingMode::ZeroPage_X
            | AddressingMode::Absolute
            | AddressingMode::Absolute_X => {
                let address = self.get_operand_address(bus, addr_mode, operand_addr);
                let mut operand = self.get_operand(bus, addr_mode, operand_addr);
                let old_bit_zero = operand & 1;
                operand >>= 1;
                self.clear_status_flag(StatusFlag::C);
                self.status |= old_bit_zero;
                bus.write(address, operand);
                self.update_zero_and_negative_flags(operand);
            }
            _ => {}
        }
    }
}
