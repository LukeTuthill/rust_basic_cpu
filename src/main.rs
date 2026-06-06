struct CPU {
    registers: [u8; 16],
    program_counter: usize,
    memory: [u8; 4096], // 4 KB
    stack: Vec<u16>,    // Stack pointer implicit
}

impl CPU {
    fn new() -> Self {
        Self {
            registers: [0; 16],
            program_counter: 0,
            memory: [0; 4096],
            stack: Vec::new(),
        }
    }

    fn get_opcode(&self) -> u16 {
        let op_byte1 = self.memory[self.program_counter] as u16;
        let op_byte2 = self.memory[self.program_counter + 1] as u16;
        return (op_byte1 << 8) | op_byte2;
    }

    fn increment_program_counter(&mut self) {
        self.program_counter += 2;
    }

    // Program flow control operations
    fn ret(&mut self) {
        let return_address = self.stack.pop();
        if let Some(addr) = return_address {
            self.program_counter = addr as usize;
        }
    }

    fn call(&mut self, address: u16) {
        self.stack.push(self.program_counter as u16);
        self.program_counter = address as usize;
    }

    fn jump(&mut self, address: u16) {
        self.program_counter = address as usize;
    }

    // Skip if equal
    fn se(&mut self, x: u8, value: u8) {
        if self.registers[x as usize] == value {
            self.increment_program_counter();
        }
    }

    fn reg_se(&mut self, x: u8, y: u8) {
        if self.registers[x as usize] == self.registers[y as usize] {
            self.increment_program_counter();
        }
    }

    // Skip if not equal
    fn sne(&mut self, x: u8, value: u8) {
        if self.registers[x as usize] != value {
            self.increment_program_counter();
        }
    }

    // Register loading / storing
    fn load(&mut self, x: u8, value: u8) {
        self.registers[x as usize] = value;
    }

    fn reg_load(&mut self, x: u8, y: u8) {
        self.registers[x as usize] = self.registers[y as usize];
    }

    // Arithmetic operations
    fn add(&mut self, x: u8, value: u8) {
        self.registers[x as usize] += value;
    }

    fn reg_add(&mut self, x: u8, y: u8) {
        self.registers[x as usize] += self.registers[y as usize];
    }

    fn reg_sub(&mut self, x: u8, y: u8) {
        self.registers[x as usize] -= self.registers[y as usize];
    }

    fn reg_subn(&mut self, x: u8, y: u8) {
        self.registers[x as usize] = self.registers[y as usize] - self.registers[x as usize];
    }

    fn reg_or(&mut self, x: u8, y: u8) {
        self.registers[x as usize] |= self.registers[y as usize];
    }

    fn reg_and(&mut self, x: u8, y: u8) {
        self.registers[x as usize] &= self.registers[y as usize];
    }

    fn reg_xor(&mut self, x: u8, y: u8) {
        self.registers[x as usize] ^= self.registers[y as usize];
    }

    fn right_shift(&mut self, x: u8) {
        self.registers[x as usize] >>= 1;
    }

    fn left_shift(&mut self, x: u8) {
        self.registers[x as usize] <<= 1;
    }

    fn decode_and_run_opcode(&mut self, opcode: u16) -> bool {
        let op_small1 = ((opcode & 0xF000) >> 12) as u8;
        let op_small2 = ((opcode & 0x0F00) >> 8) as u8;
        let op_small3 = ((opcode & 0x00F0) >> 4) as u8;
        let op_small4 = (opcode & 0x000F) as u8;

        //let op_byte1 = ((opcode & 0xFF00) >> 8) as u8;
        let op_byte2 = (opcode & 0x00FF) as u8;

        let address = opcode & 0x0FFF;
        let x = op_small2;
        let y = op_small3;
        let op_minor = op_small4;

        match op_small1 {
            0x0 => {
                match op_byte2 {
                    0x00 => {
                        return true;
                    }
                    0xE0 => { /* Clear screen */ }
                    0xEE => {
                        self.ret();
                    }
                    _ => {
                        todo!("opcode: {:04x}", opcode)
                    }
                }
            }
            0x1 => {
                self.jump(address);
            }
            0x2 => {
                self.call(address);
            }
            0x3 => {
                self.se(x, op_byte2);
            }
            0x4 => {
                self.sne(x, op_byte2);
            }
            0x5 => {
                self.reg_se(x, y);
            }
            0x6 => {
                self.load(x, op_byte2);
            }
            0x7 => {
                self.add(x, op_byte2);
            }
            0x8 => match op_minor {
                0x0 => {
                    self.reg_load(x, y);
                }
                0x1 => {
                    self.reg_or(x, y);
                }
                0x2 => {
                    self.reg_and(x, y);
                }
                0x3 => {
                    self.reg_xor(x, y);
                }
                0x4 => {
                    self.reg_add(x, y);
                },
                0x5 => {
                    self.reg_sub(x, y);
                },
                0x6 => {
                    self.right_shift(x);
                },
                0x7 => {
                    self.reg_subn(x, y);
                },
                0x8 => {
                    self.left_shift(x);
                },
                _ => {
                    todo!("opcode: {:04x}", opcode)
                }
            },
            _ => {
                todo!("opcode: {:04x}", opcode)
            }
        }
        return false;
    }

    fn run(&mut self) {
        loop {
            let opcode = self.get_opcode();
            self.increment_program_counter();
            let should_exit = self.decode_and_run_opcode(opcode);
            if should_exit {
                break;
            }
        }
    }
}

fn main() {
    let mut cpu = CPU::new();
    cpu.registers[0] = 5;
    cpu.registers[1] = 20;
    cpu.memory[0] = 0x80;
    cpu.memory[1] = 0x14;
    cpu.memory[2] = 0x00;
    cpu.memory[3] = 0x00;
    cpu.run();

    println!("{}, {}", cpu.registers[0], cpu.registers[1]);
}
