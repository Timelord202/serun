use crate::ppu::Ppu;

// Implemented for both Ram and Bus
const RAM_MIRROR_START: u16 = 0x0000;
const RAM_MIRROR_END: u16 = 0x2000;
const RAM_PRG_START: u16 = 0x8000;
const PPU_MIRROR_START: u16 = 0x2000;
const PPU_MIRROR_END: u16 = 0x4000;

pub trait Memory {
    fn read(&mut self, addr: u16) -> u8;
    fn write(&mut self, addr: u16, data: u8);
    fn load(&mut self, program: Vec<u8>);

    fn read_u16(&mut self, pos: u16) -> u16 {
        let lo = self.read(pos) as u16;
        let hi = self.read(pos.wrapping_add(1)) as u16;
        (hi << 8) | lo
    }

    fn read_u16_jmp_bug(&mut self, pos: u16) -> u16 {
        let lo = self.read(pos) as u16;
        let hi = self.read(pos & 0xFF00) as u16;
        (hi << 8) | lo
    }

    fn write_u16(&mut self, pos: u16, data: u16) {
        let hi = (data >> 8) as u8;
        let lo = (data & 0xFF) as u8;
        self.write(pos, lo);
        self.write(pos + 1, hi);
    }
}

// Ram is used under the hood for the Bus.
// It's also used for debugging the cpu, as the tests requires
// raw reading/writing to ram
pub struct Ram {
    pub raw_memory: Vec<u8>,
    prg_len: u16,
}

impl Default for Ram {
    fn default() -> Self {
        Ram {
            raw_memory: vec![0; 0x10000],
            prg_len: 0,
        }
    }
}

impl Memory for Ram {
    fn read(&mut self, addr: u16) -> u8 {
        self.raw_memory[addr as usize]
    }

    fn write(&mut self, addr: u16, data: u8) {
        self.raw_memory[addr as usize] = data;
    }

    fn load(&mut self, program: Vec<u8>) {
        self.prg_len = program.len() as u16;
        self.raw_memory[(RAM_PRG_START as usize)..(RAM_PRG_START as usize + program.len())]
            .copy_from_slice(&program[..]);
    }
}

#[derive(Default)]
pub struct Bus {
    ram: Ram,
    ppu: Ppu,
}

impl Memory for Bus {
    fn read(&mut self, addr: u16) -> u8 {
        match addr {
            RAM_MIRROR_START..RAM_MIRROR_END => self.ram.read(addr & 0b00000111_11111111 as u16),
            PPU_MIRROR_START..PPU_MIRROR_END => {
                let addr = addr & 0x2007;

                match addr {
                    0x2002 => self.ppu.read_ppustatus(),
                    0x2007 => self.ppu.read_ppudata(),
                    _ => self.ram.read(addr & 0b00100000_00000111),
                }
            }
            RAM_PRG_START..=0xFFFF => {
                if self.ram.prg_len == 0x4000 && addr >= 0xCFFF {
                    return self.ram.read(addr - 0x4000);
                }
                self.ram.read(addr)
            }
            _ => self.ram.read(addr),
        }
    }

    fn write(&mut self, addr: u16, data: u8) {
        match addr {
            RAM_MIRROR_START..RAM_MIRROR_END => {
                self.ram.write(addr & 0b00000111_11111111 as u16, data);
            }
            PPU_MIRROR_START..PPU_MIRROR_END => {
                let addr = addr & 0x2007;

                match addr {
                    0x2000 => self.ppu.write_ppuctrl(data),
                    0x2001 => self.ppu.write_ppumask(),
                    0x2006 => self.ppu.write_ppuaddr(data),
                    0x2007 => self.ppu.write_ppudata(data),
                    _ => self.ram.write(addr & 0b00100000_00000111 as u16, data),
                }
            }
            _ => {
                self.ram.write(addr, data);
            }
        }
    }

    fn load(&mut self, program: Vec<u8>) {
        self.ram.load(program);
    }
}

impl Bus {
    pub fn block(&self, start: u16, end: u16) -> &[u8] {
        &self.ram.raw_memory[start as usize..end as usize]
    }
}
