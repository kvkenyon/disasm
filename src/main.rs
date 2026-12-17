use std::env;
use std::fs::{self, File};

use std::io::{self, BufReader, BufWriter, Bytes, Read, Write};

/*
 *
 * Disassembler for Intel 8086
 *
 * Take binary and decode it to assembly.
 *
 */

struct Intel8086 {
    bytes: Bytes<BufReader<File>>,
}

impl Intel8086 {
    const REG: [[&str; 2]; 8] = [
        ["al", "ax"],
        ["cl", "cx"],
        ["dl", "dx"],
        ["bl", "bx"],
        ["ah", "sp"],
        ["ch", "bp"],
        ["dh", "si"],
        ["bh", "di"],
    ];

    const RM: [&str; 8] = [
        "bx + si", "bx + di", "bp + si", "bp + di", "si", "di", "bp", "bx",
    ];

    fn new(file: File) -> Self {
        Self {
            bytes: BufReader::new(file).bytes(),
        }
    }

    fn fetch_byte(&mut self) -> io::Result<Option<u8>> {
        self.bytes.next().transpose()
    }

    fn decode(&mut self, hi: &u8, lo: &u8) -> Option<String> {
        self.decode_4bit_opcode(hi, lo)
            .or_else(|| self.decode_6bit_opcode(hi, lo))
            .or_else(|| self.decode_7bit_opcode(hi, lo))
            .or_else(|| Self::decode_8bit_opcode(hi, lo))
    }

    fn decode_4bit_opcode(&mut self, hi: &u8, lo: &u8) -> Option<String> {
        let opcode = hi >> 4;
        match opcode {
            0b1011 => {
                let w = (hi >> 3) & 1;
                let dst = Self::register(&(hi & 0x7), &w)
                    .expect("reg is required for immediate to register move");
                let data = if w == 0 {
                    format!("{}", *lo as i8)
                } else {
                    let byte = self
                        .fetch_byte()
                        .expect("Expected hi byte for imm16")
                        .unwrap();
                    let imm = ((byte as u16) << 8) | (*lo as u16);
                    format!("{}", imm as i16)
                };
                Some(Self::mov(&dst, &data))
            }
            _ => None,
        }
    }

    fn bytes_to_dst_src(&mut self, hi: &u8, lo: &u8) -> (String, String) {
        let d = (hi >> 1) & 0x1;
        let w = hi & 0x1;
        let mode = lo >> 6;
        let reg = (lo >> 3) & 0x7;
        let rm = lo & 0x7;
        let reg_op = Self::register(&reg, &w).expect("from_to_reg_mem requires valid reg");
        let rm_op = self.mode(&rm, &mode, Some(&w));
        if d == 1 {
            (reg_op, rm_op)
        } else {
            (rm_op, reg_op)
        }
    }

    fn decode_6bit_opcode(&mut self, hi: &u8, lo: &u8) -> Option<String> {
        let opcode = hi >> 2;
        match opcode {
            0b100_010 => {
                let (dst, src) = self.bytes_to_dst_src(hi, lo);
                Some(Self::mov(&dst, &src))
            }
            0b000_000 => {
                let (dst, src) = self.bytes_to_dst_src(hi, lo);
                Some(Self::add(&dst, &src))
            }
            0b001_010 => {
                let (dst, src) = self.bytes_to_dst_src(hi, lo);
                Some(Self::sub(&dst, &src))
            }
            0b001_110 => {
                let (dst, src) = self.bytes_to_dst_src(hi, lo);
                Some(Self::cmp(&dst, &src))
            }
            0b100_000 => {
                // Immediate to Register/Memory
                let s = (hi >> 1) & 1;
                let w = hi & 1;
                let alu_op = (lo >> 3) & 0b111;
                let mode = (lo >> 6) & 0b11;
                let rm = lo & 0b111;

                let dst = self.mode(&rm, &mode, Some(&w));
                let data = if s == 1 {
                    // Sign-extend 8-bit Immediate to 16-bit
                    if w == 1 {
                        let byte = self
                            .fetch_byte()
                            .expect("Expected lo byte for imm8")
                            .unwrap();

                        format!("{}", byte as i8 as i16)
                    } else {
                        panic!("Sign-extension requires w = 0b1");
                    }
                } else if w == 1 {
                    let hi_imm = self
                        .fetch_byte()
                        .expect("Expected hi byte for imm16")
                        .unwrap();

                    let lo_imm = self
                        .fetch_byte()
                        .expect("Expected lo byte for imm16")
                        .unwrap();
                    format!("{}", (hi_imm as u16) << 8 | (lo_imm as u16))
                } else {
                    let lo_imm = self
                        .fetch_byte()
                        .expect("Expected lo byte for imm8")
                        .unwrap();
                    format!("{}", lo_imm)
                };

                match alu_op {
                    0b000 => Some(Self::add(&dst, &data)),
                    0b101 => Some(Self::sub(&dst, &data)),
                    0b111 => Some(Self::cmp(&dst, &data)),
                    _ => panic!("Not supported."),
                }
            }
            _ => None,
        }
    }

    fn decode_7bit_opcode(&mut self, hi: &u8, lo: &u8) -> Option<String> {
        let opcode = hi >> 1;
        match opcode {
            0b0000010 => {
                // Immediate to accumulator (add)
                let w = hi & 1;
                let (dst, src) = self.imm2acc(lo, &w);
                Some(Self::add(&dst, &src))
            }
            0b0010110 => {
                let w = hi & 1;
                let (dst, src) = self.imm2acc(lo, &w);
                Some(Self::sub(&dst, &src))
            }
            0b0011110 => {
                let w = hi & 1;
                let (dst, src) = self.imm2acc(lo, &w);
                Some(Self::cmp(&dst, &src))
            }
            0b1100011 => {
                // Immediate to register/memory
                // mov [1 1 0 0 0 1 1 w | mod 0 0 0 r/m | disp-lo | disp-hi | data | data if w == 1]
                let w = hi & 1;
                let mode = (lo >> 6) & 0x7;
                let rm = lo & 0x7;
                let dst = self.mode(&rm, &mode, Some(&w));
                let src = if w == 1 {
                    format!("{}", self.disp_16())
                } else {
                    format!("{}", self.disp_8())
                };
                Some(Self::mov(&dst, &src))
            }
            0b1010000 => {
                // Memory to accumulator
                let w = hi & 1;
                let (addr, acc) = self.addr_acc(lo, &w);
                Some(Self::mov(&acc, &addr))
            }
            0b1010001 => {
                // Accumulator to memory
                let w = hi & 1;
                let (addr, acc) = self.addr_acc(lo, &w);
                Some(Self::mov(&addr, &acc))
            }
            _ => None,
        }
    }

    fn decode_8bit_opcode(hi: &u8, lo: &u8) -> Option<String> {
        match hi {
            0b0111_0100 => Some(format!("je {}", *lo as i8)),
            0b0111_1100 => Some(format!("jl {}", *lo as i8)),
            0b0111_1110 => Some(format!("jle {}", *lo as i8)),
            0b0111_0010 => Some(format!("jb {}", *lo as i8)),
            0b0111_0110 => Some(format!("jbe {}", *lo as i8)),
            0b0111_1010 => Some(format!("jp {}", *lo as i8)),
            0b0111_0000 => Some(format!("jo {}", *lo as i8)),
            0b0111_1000 => Some(format!("js {}", *lo as i8)),
            0b0111_0101 => Some(format!("jne {}", *lo as i8)),
            0b0111_1101 => Some(format!("jnl {}", *lo as i8)),
            0b0111_1111 => Some(format!("jnle {}", *lo as i8)),
            0b0111_0011 => Some(format!("jnb {}", *lo as i8)),
            0b0111_0111 => Some(format!("jnbe {}", *lo as i8)),
            0b0111_1011 => Some(format!("jnp {}", *lo as i8)),
            0b0111_0001 => Some(format!("jno {}", *lo as i8)),
            0b0111_1001 => Some(format!("jns {}", *lo as i8)),
            0b1110_0010 => Some(format!("loop {}", *lo as i8)),
            0b1110_0001 => Some(format!("loopz {}", *lo as i8)),
            0b1110_0000 => Some(format!("loopnz {}", *lo as i8)),
            0b1110_0011 => Some(format!("jcxz {}", *lo as i8)),
            _ => None,
        }
    }

    fn register(reg: &u8, w: &u8) -> Option<String> {
        if *reg > 7 || *w > 2 {
            None
        } else {
            Some(Self::REG[*reg as usize][*w as usize].to_string())
        }
    }

    fn mode(&mut self, rm: &u8, mode: &u8, w: Option<&u8>) -> String {
        let eac = Self::RM[*rm as usize];
        match mode {
            0b00 => {
                // Memory mode (No displacement except R/M = 0b110)
                if *rm == 0b110 {
                    format!("[{}]", self.disp_16())
                } else {
                    // Direct Address
                    format!("[{eac}]").to_string()
                }
            }
            0b01 => {
                // Memory mode (8-bit displacement)
                let disp_8 = self.disp_8();
                if disp_8 < 0 {
                    format!("[{eac} - {}]", -disp_8)
                } else {
                    format!("[{eac} + {}]", disp_8)
                }
            }
            0b10 => {
                // Memory mode (16-bit displacement)
                let disp_16 = self.disp_16() as i16;
                if disp_16 < 0 {
                    format!("[{eac} - {}]", -disp_16)
                } else {
                    format!("[{eac} + {}]", disp_16)
                }
            }
            0b11 => {
                assert!(w.is_some());
                Self::register(rm, w.unwrap()).unwrap()
            }
            _ => panic!("Invalid mode."),
        }
    }

    fn disp_16(&mut self) -> u16 {
        let disp_lo = self.fetch_byte().expect("Expected disp-lo byte.").unwrap();
        let disp_hi = self.fetch_byte().expect("Expected disp-hi byte.").unwrap();
        ((disp_hi as u16) << 8) | (disp_lo as u16)
    }

    fn disp_8(&mut self) -> i16 {
        self.fetch_byte().expect("Expected disp-lo byte.").unwrap() as i8 as i16
    }

    fn addr_acc(&mut self, addr_lo: &u8, w: &u8) -> (String, String) {
        if *w == 1 {
            let addr_hi = self
                .fetch_byte()
                .expect("Accumulator to memory with w=1 requires addr-hi byte")
                .unwrap();
            let addr = (addr_hi as u16) << 8 | (*addr_lo as u16);
            (format!("[{addr}]"), "ax".to_string())
        } else {
            (format!("[{addr_lo}]"), "al".to_string())
        }
    }

    fn imm2acc(&mut self, data: &u8, w: &u8) -> (String, String) {
        if *w == 1 {
            let data2 = self
                .fetch_byte()
                .expect("Expected data byte for w=1")
                .unwrap();
            let imm16 = ((data2 as u16) << 8) | (*data as u16);
            ("ax".to_string(), format!("{}", imm16))
        } else {
            ("al".to_string(), format!("{}", *data as i8))
        }
    }

    fn add(dst: &str, src: &str) -> String {
        Self::bop("add", dst, src)
    }

    fn sub(dst: &str, src: &str) -> String {
        Self::bop("sub", dst, src)
    }

    fn cmp(dst: &str, src: &str) -> String {
        Self::bop("cmp", dst, src)
    }

    fn mov(dst: &str, src: &str) -> String {
        Self::bop("mov", dst, src)
    }

    fn bop(instr: &str, dst: &str, src: &str) -> String {
        format!("{instr} {dst}, {src}")
    }

    pub fn run(&mut self) {
        while let Ok(Some(byte)) = self.fetch_byte() {
            if let Ok(Some(byte2)) = self.fetch_byte() {
                match self.decode(&byte, &byte2) {
                    Some(instr) => println!("{instr}\n"),
                    None => {
                        println!("{byte:08b} {byte2:08b}");
                        println!("Decode error\n")
                    }
                }
            }
        }
    }
}

fn main() -> io::Result<()> {
    let args: Vec<String> = env::args().collect();

    let file_path = &args[1];

    // let out_file_path = format!("{file_path}.asm");

    let file = File::open(file_path)?;

    let mut cpu = Intel8086::new(file);

    cpu.run();

    Ok(())
}

#[allow(unused)]
fn to_file(file_path: &str, out_file_path: &str) -> io::Result<()> {
    // TODO(kevin): Support write to stdout or file
    let outf = fs::File::create(out_file_path)?;
    let mut writer = BufWriter::new(outf);

    writeln!(
        writer,
        "; ========================================================================"
    )?;
    writeln!(writer, "; {file_path}")?;
    writeln!(
        writer,
        "; ========================================================================"
    )?;
    writeln!(writer)?;
    writeln!(writer, "bits 16")?;
    writeln!(writer)?;

    Ok(())
}
