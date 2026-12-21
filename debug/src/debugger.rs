use eframe::egui;
use egui::{Color32, RichText};
use serun::emulator::Emulator;
use std::cmp;
use std::path::PathBuf;

// Controls how many addresses are displayed in the debugger
const DEBUG_ADDRS: usize = 11;
const MEM_LEN: usize = 0x10000;

pub fn run_debugger(path: PathBuf) -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([500.0, 600.0]),
        ..Default::default()
    };
    eframe::run_native(
        "CPU Debugger",
        options,
        Box::new(|cc| {
            cc.egui_ctx.set_zoom_factor(1.5);
            Ok(Box::new(UiState::new(path)))
}),
    )
}

struct UiState<'a> {
    emulator: Emulator<'a>,
    addr_filter: String,
    curr_addr: u16,
}

impl UiState<'_> {
    fn new(path: PathBuf) -> Self {
        let emulator = Emulator::new(path);
        let pc = emulator.cpu.pc;
        Self { emulator, curr_addr: pc, addr_filter: String::new() }
    }
}

impl eframe::App for UiState<'_> {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        // TODO: Find better way to run cpu and send info across threads
        //emulator.execute_instruction();
        let pc = self.emulator.cpu.pc as usize;
        let min_addr = cmp::min(MEM_LEN - DEBUG_ADDRS, pc.saturating_sub(DEBUG_ADDRS / 2));
        let max_addr = cmp::min(MEM_LEN, min_addr + DEBUG_ADDRS);
        let visible_addrs = self.emulator
            .bus
            .block(min_addr as u16, max_addr as u16)
            .to_vec();

        egui::CentralPanel::default().show_inside(ui, |ui| {
            ui.vertical(|ui| {
                ui.vertical(|ui| {
                    ui.horizontal(|ui| {
                        ui.label(format!("a: {:X}", self.emulator.cpu.register_a));
                        ui.label(format!("x: {:X}", self.emulator.cpu.register_x));
                        ui.label(format!("y: {:X}", self.emulator.cpu.register_y));
                    });
                    ui.horizontal(|ui| {
                        ui.label(format!("sp: {:X}", self.emulator.cpu.sp));
                        ui.label(format!("pc: {:X}", self.emulator.cpu.pc));
                        ui.label(format!("status: {:X}", self.emulator.cpu.status));
                    });
                });

                ui.add_space(10.0);
                ui.separator();
                ui.add_space(10.0);

                let response = ui.add(
                    egui::TextEdit::singleline(&mut self.addr_filter)
                    .char_limit(4)
                );

                if response.changed() {
                    self.addr_filter.retain(|c| c.is_ascii_hexdigit());
                    
                    if self.addr_filter.is_empty() {
                        self.curr_addr = self.emulator.cpu.pc;
                    }
                    else {
                        self.curr_addr = u16::from_str_radix(self.addr_filter.as_ref(), 16).expect("Invalid hex string");
                    }
                }

                // Displays memory addresses
                ui.vertical(|ui| {
                    let curr_addr = self.curr_addr as usize;
                    let mem_len = visible_addrs.len();
                    let half_mem_len = mem_len / 2;
                    let max_addr = 0xFFFFusize;
                    let start_addr = if curr_addr < half_mem_len {
                        0
                    } else if curr_addr > max_addr - half_mem_len {
                        max_addr - mem_len + 1
                    } else {
                        curr_addr - half_mem_len
                    };

                    for i in 0..mem_len {
                        let addr = start_addr + i;
                        let mut text = format!("0x{:04X}: {:02X}", addr, visible_addrs[i]);

                        if addr == pc {
                            text.insert_str(0, "-> ");
                            ui.label(RichText::new(text).color(Color32::GREEN));
                        } else {
                            text.insert_str(0, "     ");
                            ui.label(text);
                        }
                    }
                });
                ui.add_space(10.0);
                
                let execute_button = ui.add(egui::Button::new("Execute"));

                if execute_button.clicked() {
                    self.emulator.execute_instruction();

                    if self.addr_filter.is_empty() {
                        self.curr_addr = self.emulator.cpu.pc;
                    }
                }
            });
        });

        ui.request_repaint();
    }
}
