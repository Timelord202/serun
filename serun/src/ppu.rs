use bitflags::bitflags;

bitflags! {
    #[derive(Default)]
    struct Ppuctrl: u8 {
        const INCREMENT_ADDR = 0b0000_0100;
    }
}

impl Ppuctrl {
    fn get_vram_increment(&self) -> u16 {
        if self.contains(Ppuctrl::INCREMENT_ADDR) {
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
}

impl Default for Ppu {
    fn default() -> Self {
        Ppu {
            chr_rom: Vec::new(),
            palette_table: [0; 32],
            vram: [0; 2048],
            w: false,
            t: 0,
            v: 0,
            temp_buf: 0,
            ppuctrl: Ppuctrl::default(),
        }
    }
}

impl Ppu {
    // register 0x2000 (placeholder)
    pub fn write_ppuctrl(&self) {}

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
            0x3F00..0x4000 => {
                self.palette_table[addr - 0x3F00] = value;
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
