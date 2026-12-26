use bitflags::bitflags;

bitflags! {
    #[derive(Default)]
    struct Ppuctrl: u8 {
        const VRAM_INCREMENT = 0b0000_0100;
    }
}

bitflags! {
    #[derive(Default)]
    struct Ppustatus: u8 {
        const SPRITE_OVERFLOW = 0b0010_0000;
        const SPRITE_HIT_FLAG = 0b0100_0000;
        const VBLANK = 0b1000_0000;
    }
}

impl Ppuctrl {
    fn get_vram_increment(&self) -> u16 {
        if self.contains(Ppuctrl::VRAM_INCREMENT) {
            return 32;
        }
        1
    }
}

pub struct Ppu {
    chr_rom: Vec<u8>,
    palette_table: [u8; 32],
    vram: [u8; 2048],
    // Toggle for writing hi/low byte to PPUADDR
    w: bool,
    // Temporary addr used when writing to PPUDATA
    t: u16,
    // Holds complete address when writing to PPUDATA
    v: u16,
    // Used in PPUDATA for temporarily holding data
    temp_buf: u8,
    ppuctrl: Ppuctrl,
    ppustatus: Ppustatus,
}

impl Ppu {
    pub fn new(chr_rom: Vec<u8>) -> Self {
        Ppu {
            chr_rom,
            palette_table: [0; 32],
            vram: [0; 2048],
            w: false,
            t: 0,
            v: 0,
            temp_buf: 0,
            ppuctrl: Ppuctrl::default(),
            ppustatus: Ppustatus::default(),
        }
    }
    // register 0x2000
    pub fn write_ppuctrl(&mut self, value: u8) {
        let xy_scroll_pos = (value & 0b000_0011) as u16;
        self.t |= xy_scroll_pos << 10;
    }

    pub fn read_ppustatus(&mut self) -> u8 {
        self.w = false;
        self.ppustatus.set(Ppustatus::VBLANK, true);
        self.ppustatus.bits()
    }

    // register 0x2001 (placeholder)
    pub fn write_ppumask(&self) {}

    // register 0x2006
    pub fn write_ppuaddr(&mut self, value: u8) {
        // Write hi byte
        if !self.w {
            self.t = (self.t & 0x00FF) | ((value as u16) << 8) & 0x3F00;
        }
        // Write lo byte
        else {
            self.t = (self.t & 0xFF00) | value as u16;
            self.v = self.t;
        }
        self.w = !self.w;
    }

    // register 0x2007
    pub fn read_ppudata(&mut self) -> u8 {
        let initial_buf = self.temp_buf;
        let addr = (self.v & 0x3FFF) as usize;

        if (0x3F00..0x4000).contains(&addr) {
            self.increment_vram();
            self.temp_buf = self.palette_table[addr - 0x3F00];
            return self.temp_buf;
        }

        self.temp_buf = match addr {
            0..0x2000 => self.chr_rom[addr],
            0x2000..0x3F00 => self.vram[addr - 0x2000],
            _ => panic!("Fail"),
        };

        self.increment_vram();
        initial_buf
    }

    // register 0x2007
    pub fn write_ppudata(&mut self, value: u8) {
        let addr = (self.v & 0x3FFF) as usize;
        match addr {
            0..0x2000 => {
                self.chr_rom[addr] = value;
            }
            0x2000..0x3F00 => {
                self.vram[addr - 0x2000] = value;
            }
            // 0x3F1F..0x4000 are mirrors of 0x3F00..0x3F1F
            0x3F00..0x4000 => {
                let mirrored_addr = addr & 0x1F;
                self.palette_table[mirrored_addr] = value;
            }
            _ => {}
        }
        self.increment_vram();
    }

    fn increment_vram(&mut self) {
        let increment = self.ppuctrl.get_vram_increment();
        self.v = self.v.wrapping_add(increment) & 0x7FFF;
    }
}

#[cfg(test)]
mod tests {
    use crate::emulator::Emulator;
    use std::path::PathBuf;

    #[test]
    fn palette_ram() {
        let path = PathBuf::from("../test_roms/ppu/palette_ram.nes");
        let mut emulator = Emulator::new(path);
        emulator.execute_test();
    }
}
