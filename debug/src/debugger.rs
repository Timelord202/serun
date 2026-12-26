use eframe::egui;
use egui::{Color32, RichText};
use serun::emulator::Emulator;
use serun::memory::{Memory, Bus};
use serun::opcodes::{AddressingMode, CPU_OPCODES};
use std::path::PathBuf;

// Controls how many addresses are displayed in the debugger in addition to the pc
const NUM_PADDED_ADDRS: u16 = 5;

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

struct UiState {
    emulator: Emulator<Bus>,
    addr_filter: String,
    curr_addr: u16,
}

impl UiState {
    fn new(path: PathBuf) -> Self {
        let emulator = Emulator::new(path);
        let pc = emulator.cpu.pc;
        Self {
            emulator,
            curr_addr: pc,
            addr_filter: String::new(),
        }
    }

    fn show_execute_button(&mut self, ui: &mut egui::Ui) {
        if ui.add(egui::Button::new("Execute")).clicked() {
            self.emulator.execute_instruction();

            if self.addr_filter.is_empty() {
                self.curr_addr = self.emulator.cpu.pc;
            }
        }
        ui.add_space(5.0);
        if ui.add(egui::Button::new("Execute 10,000")).clicked() {
            for _ in 0..10_000 {
                self.emulator.execute_instruction();
            }

            if self.addr_filter.is_empty() {
                self.curr_addr = self.emulator.cpu.pc;
            }
        }
    }

    fn show_registers(&self, ui: &mut egui::Ui) {
        ui.vertical(|ui| {
            ui.horizontal(|ui| {
                ui.label(format!("a: {:X}", self.emulator.cpu.register_a));
                ui.label(format!("x: {:X}", self.emulator.cpu.register_x));
                ui.label(format!("y: {:X}", self.emulator.cpu.register_y));
            });
            ui.horizontal(|ui| {
                ui.label(format!("sp: {:X}", self.emulator.cpu.sp));
                ui.label(format!("pc: {:X}", self.emulator.cpu.pc));
                ui.label(format!("status: {:08b}", self.emulator.cpu.status));
            });
        });
    }

    fn show_filter(&mut self, ui: &mut egui::Ui) {
        let filter =
            ui.add(egui::TextEdit::singleline(&mut self.addr_filter).char_limit(4).hint_text("Jump to..."));

        if filter.changed() {
            self.addr_filter.retain(|c| c.is_ascii_hexdigit());

            if self.addr_filter.is_empty() {
                self.curr_addr = self.emulator.cpu.pc;
            } else {
                self.curr_addr = u16::from_str_radix(self.addr_filter.as_ref(), 16)
                    .expect("Invalid hex string");
            }
        }
    }

    fn show_memory(&mut self, visible_addrs: Vec<u16>, ui: &mut egui::Ui) {
        ui.vertical(|ui| {
            let mut binary_text ;
            let mut assembly_text = String::new();

            for addr in visible_addrs {
                let data = self.emulator.bus.read(addr);
                binary_text = format!("0x{:04X}: 0x{:02X}", addr, data);
                let instruction = CPU_OPCODES.get(&data);

                if let Some(instr) = instruction {
                    assembly_text = format!("{}", instr.op_str);

                    if !matches!(
                        instr.addressing_mode,
                        AddressingMode::NoneAddressing
                            | AddressingMode::Accumulator
                    ) {
                        let operand_addr = self.emulator.cpu.get_operand_address(
                            &mut self.emulator.bus,
                            &instr.addressing_mode,
                            addr + 1,
                        );
                        let operand = self.emulator.bus.read(operand_addr);
                        assembly_text =
                            format!("{} 0x{:04X}, 0x{:02X}", instr.op_str, operand_addr, operand);
                    }
                }

                if addr == self.emulator.cpu.pc {
                    binary_text.insert_str(0, "-> ");
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(binary_text).color(Color32::GREEN));
                        ui.add_space(10.0);
                        ui.label(RichText::new(&assembly_text).color(Color32::GREEN));
                    });
                } else {
                    binary_text.insert_str(0, "     ");
                    ui.horizontal(|ui| {
                        ui.label(binary_text);
                        ui.add_space(10.0);
                        ui.label(&assembly_text);
                    });
                }
            }
        });
    }
}

impl eframe::App for UiState {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let lower_bound = self.curr_addr.saturating_sub(NUM_PADDED_ADDRS);
        let upper_bound = self.curr_addr.saturating_add(NUM_PADDED_ADDRS);
        let visible_addrs: Vec<u16> = (lower_bound..=upper_bound).collect();

        egui::CentralPanel::default().show_inside(ui, |ui| {
            ui.vertical(|ui| {
                self.show_registers(ui);

                ui.add_space(10.0);
                ui.separator();
                ui.add_space(10.0);

                self.show_filter(ui);

                self.show_memory(visible_addrs, ui);

                ui.add_space(10.0);

                self.show_execute_button(ui);
            });
        });
    }
}
