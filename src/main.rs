#![allow(dead_code, unused_variables)]

mod sim86_decode;

use std::env;
use std::fmt;
use std::fs::File;
use std::io::{self, BufReader, Bytes, Read};

#[derive(Copy, Clone, Debug)]
enum RegPart {
    Low,  // bits 0..<4 (al)
    High, // bits 4..<8 (ah)
    Full, // bits 0..<8 (ax, bx, cx, dx, bp, si, di, sp)
}

#[derive(Copy, Clone, Debug)]
struct Reg(&'static str, usize, RegPart);

impl fmt::Display for Reg {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.0)
    }
}

#[derive(Copy, Clone, Debug)]
enum Offset {
    // TODO(kevin): Handle signed offset
    Disp8(i16),
    Disp16(u16),
}

impl fmt::Display for Offset {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match *self {
            Offset::Disp8(d) => d.fmt(f),
            Offset::Disp16(d) => d.fmt(f),
        }
    }
}

#[derive(Copy, Clone, Debug)]
enum EffAddr {
    Unary(Reg, Option<Offset>),
    Binary(Reg, Reg, Option<Offset>),
    DirectAddress(u16),
}

impl fmt::Display for EffAddr {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            EffAddr::Unary(reg, Some(offset)) => write!(f, "{reg} + {offset}"),
            EffAddr::Unary(reg, None) => write!(f, "{reg}"),
            EffAddr::Binary(a, b, Some(offset)) => write!(f, "{a} + {b} + {offset}"),
            EffAddr::Binary(a, b, None) => write!(f, "{a} + {b}"),
            EffAddr::DirectAddress(addr) => addr.fmt(f),
        }
    }
}

impl EffAddr {
    pub fn disp8(&mut self, disp: i16) {
        match self {
            EffAddr::Unary(_, slot @ None) => *slot = Some(Offset::Disp8(disp)),
            EffAddr::Binary(_, _, slot @ None) => *slot = Some(Offset::Disp8(disp)),
            _ => {}
        }
    }
    pub fn disp16(&mut self, disp: u16) {
        match self {
            EffAddr::Unary(_, slot @ None) => *slot = Some(Offset::Disp16(disp)),
            EffAddr::Binary(_, _, slot @ None) => *slot = Some(Offset::Disp16(disp)),
            _ => {}
        }
    }
}

#[derive(Copy, Clone, Debug)]
struct Mem(EffAddr);

impl fmt::Display for Mem {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "[{}]", self.0)
    }
}

#[derive(Copy, Clone, Debug)]
enum Data {
    Imm8(u8),
    Imm16(u16),
    SignedImm8(i8),
    SignedImm16(i16),
}

impl fmt::Display for Data {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Data::Imm8(d) => d.fmt(f),
            Data::Imm16(d) => d.fmt(f),
            Data::SignedImm8(d) => d.fmt(f),
            Data::SignedImm16(d) => d.fmt(f),
        }
    }
}

#[derive(Copy, Clone, Debug)]
enum Operand {
    R(Reg),
    M(Mem),
    Imm(Data),
}

impl fmt::Display for Operand {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Operand::R(reg) => reg.fmt(f),
            Operand::M(mem) => mem.fmt(f),
            Operand::Imm(d) => d.fmt(f),
        }
    }
}

type Inc8 = i8;

#[derive(Copy, Clone, Debug)]
enum Instr {
    Mov(Operand, Operand),
    Add(Operand, Operand),
    Sub(Operand, Operand),
    Cmp(Operand, Operand),
    Je(Inc8),
    Jl(Inc8),
    Jle(Inc8),
    Jb(Inc8),
    Jbe(Inc8),
    Jp(Inc8),
    Jo(Inc8),
    Js(Inc8),
    Jne(Inc8),
    Jnl(Inc8),
    Jnle(Inc8),
    Jnb(Inc8),
    Jnbe(Inc8),
    Jnp(Inc8),
    Jno(Inc8),
    Jns(Inc8),
    Loop(Inc8),
    Loopz(Inc8),
    LoopNz(Inc8),
    Jcxz(Inc8),
}

impl fmt::Display for Instr {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Instr::Mov(d, s) => write!(f, "mov {d}, {s}"),
            Instr::Add(d, s) => write!(f, "add {d}, {s}"),
            Instr::Sub(d, s) => write!(f, "sub {d}, {s}"),
            Instr::Cmp(d, s) => write!(f, "cmp {d}, {s}"),
            Instr::Je(i) => write!(f, "je {i}"),
            Instr::Jl(i) => write!(f, "jl {i}"),
            Instr::Jle(i) => write!(f, "jle {i}"),
            Instr::Jb(i) => write!(f, "jb {i}"),
            Instr::Jbe(i) => write!(f, "jbe {i}"),
            Instr::Jp(i) => write!(f, "jp {i}"),
            Instr::Jo(i) => write!(f, "jo {i}"),
            Instr::Js(i) => write!(f, "js {i}"),
            Instr::Jne(i) => write!(f, "jne {i}"),
            Instr::Jnl(i) => write!(f, "jnl {i}"),
            Instr::Jnle(i) => write!(f, "jnle {i}"),
            Instr::Jnb(i) => write!(f, "jnb {i}"),
            Instr::Jnbe(i) => write!(f, "jnbe {i}"),
            Instr::Jnp(i) => write!(f, "jnp {i}"),
            Instr::Jno(i) => write!(f, "jno {i}"),
            Instr::Jns(i) => write!(f, "jns {i}"),
            Instr::Loop(i) => write!(f, "loop {i}"),
            Instr::Loopz(i) => write!(f, "loopz {i}"),
            Instr::LoopNz(i) => write!(f, "loopnz {i}"),
            Instr::Jcxz(i) => write!(f, "jcxz {i}"),
        }
    }
}

enum Value {
    U8(u8),
    U16(u16),
    I8(i8),
    I16(i16),
}

impl fmt::Display for Value {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Value::U8(v) => write!(f, "{v:#06x}"),
            Value::U16(v) => write!(f, "{v:#06x}"),
            Value::I8(v) => write!(f, "{v:#06x}"),
            Value::I16(v) => write!(f, "{v:#06x}"),
        }
    }
}

struct Registers {
    file: [u16; 12],
}

impl Registers {
    const AL: Reg = Reg("al", 0, RegPart::Low);
    const AH: Reg = Reg("ah", 0, RegPart::High);
    const AX: Reg = Reg("ax", 0, RegPart::Full);

    const CL: Reg = Reg("cl", 1, RegPart::Low);
    const CH: Reg = Reg("ch", 1, RegPart::High);
    const CX: Reg = Reg("cx", 1, RegPart::Full);

    const DL: Reg = Reg("dl", 2, RegPart::Low);
    const DH: Reg = Reg("dh", 2, RegPart::High);
    const DX: Reg = Reg("dx", 2, RegPart::Full);

    const BL: Reg = Reg("bl", 3, RegPart::Low);
    const BH: Reg = Reg("bh", 3, RegPart::High);
    const BX: Reg = Reg("bx", 3, RegPart::Full);

    const SP: Reg = Reg("sp", 4, RegPart::Full);
    const BP: Reg = Reg("bp", 5, RegPart::Full);
    const SI: Reg = Reg("si", 6, RegPart::Full);
    const DI: Reg = Reg("di", 7, RegPart::Full);

    // The segment registers contain four 16-bit registers:
    // Code Segment(CS), Data Segment(DS), Stack segment(SS) and Extra Segment(ES).
    const CS: Reg = Reg("cs", 8, RegPart::Full);
    const DS: Reg = Reg("ds", 9, RegPart::Full);
    const SS: Reg = Reg("ss", 10, RegPart::Full);
    const ES: Reg = Reg("es", 11, RegPart::Full);

    const REG: [[Reg; 2]; 8] = [
        [Self::AL, Self::AX],
        [Self::CL, Self::CX],
        [Self::DL, Self::DX],
        [Self::BL, Self::BX],
        [Self::AH, Self::SP],
        [Self::CH, Self::BP],
        [Self::DH, Self::SI],
        [Self::BH, Self::DI],
    ];

    fn new() -> Self {
        Self { file: [0; 12] }
    }

    fn segreg(sr: &u8) -> Reg {
        // OO=ES, 01=CS, 10=SS, 11 =DS
        match sr {
            0 => Self::ES,
            1 => Self::CS,
            2 => Self::SS,
            3 => Self::DS,
            _ => panic!("invalid segreg sr={}", sr),
        }
    }

    fn decode(reg: &u8, w: &u8) -> Option<Reg> {
        if *reg > 7 || *w > 2 {
            None
        } else {
            Some(Self::REG[*reg as usize][*w as usize])
        }
    }

    fn read(&self, reg: &Reg) -> Value {
        let x = self.file[reg.1];
        match reg.2 {
            RegPart::Low => Value::U8((x & 0xFF) as u8),
            RegPart::High => Value::U8((x >> 8) as u8),
            RegPart::Full => Value::U16(x),
        }
    }

    fn write(&mut self, reg: &Reg, val: &Value) {
        match val {
            Value::U8(v) => match reg.2 {
                RegPart::Low => self.file[reg.1] |= *v as u16,
                RegPart::High => self.file[reg.1] |= (*v as u16) << 8,
                RegPart::Full => self.file[reg.1] = *v as u16,
            },
            Value::U16(v) => match reg.2 {
                RegPart::Low => self.file[reg.1] |= *v,
                RegPart::High => self.file[reg.1] |= *v,
                RegPart::Full => self.file[reg.1] = *v,
            },
            Value::I8(v) => todo!(),
            Value::I16(v) => todo!(),
        }
    }
}

impl fmt::Display for Registers {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "Final Registers:")?;
        writeln!(f, "     ax: {:#06x} ({})", self.file[0], self.file[0])?;
        writeln!(f, "     bx: {:#06x} ({})", self.file[3], self.file[3])?;
        writeln!(f, "     cx: {:#06x} ({})", self.file[1], self.file[1])?;
        writeln!(f, "     dx: {:#06x} ({})", self.file[2], self.file[2])?;
        writeln!(f, "     sp: {:#06x} ({})", self.file[4], self.file[4])?;
        writeln!(f, "     bp: {:#06x} ({})", self.file[5], self.file[5])?;
        writeln!(f, "     si: {:#06x} ({})", self.file[6], self.file[6])?;
        writeln!(f, "     di: {:#06x} ({})", self.file[7], self.file[7])?;
        writeln!(f, "     es: {:#06x} ({})", self.file[8], self.file[8])?;
        writeln!(f, "     cs: {:#06x} ({})", self.file[9], self.file[9])?;
        writeln!(f, "     ss: {:#06x} ({})", self.file[10], self.file[10])?;
        writeln!(f, "     ds: {:#06x} ({})", self.file[10], self.file[11])?;
        Ok(())
    }
}

struct Intel8086 {
    bytes: Bytes<BufReader<File>>,
    registers: Registers,
}

impl Intel8086 {
    const RM: [EffAddr; 8] = [
        EffAddr::Binary(Registers::BX, Registers::SI, None),
        EffAddr::Binary(Registers::BX, Registers::DI, None),
        EffAddr::Binary(Registers::BP, Registers::SI, None),
        EffAddr::Binary(Registers::BP, Registers::DI, None),
        EffAddr::Unary(Registers::SI, None),
        EffAddr::Unary(Registers::DI, None),
        EffAddr::Unary(Registers::BP, None),
        EffAddr::Unary(Registers::BX, None),
    ];

    fn new(file: File) -> Self {
        Self {
            bytes: BufReader::new(file).bytes(),
            registers: Registers::new(),
        }
    }

    fn fetch_byte(&mut self) -> io::Result<Option<u8>> {
        self.bytes.next().transpose()
    }

    fn decode(&mut self, hi: &u8, lo: &u8) -> Option<Instr> {
        self.decode_4bit_opcode(hi, lo)
            .or_else(|| self.decode_6bit_opcode(hi, lo))
            .or_else(|| self.decode_7bit_opcode(hi, lo))
            .or_else(|| self.decode_8bit_opcode(hi, lo))
    }

    fn decode_4bit_opcode(&mut self, hi: &u8, lo: &u8) -> Option<Instr> {
        let opcode = hi >> 4;
        match opcode {
            0b1011 => {
                let w = (hi >> 3) & 1;
                let dst = Registers::decode(&(hi & 0x7), &w)
                    .expect("reg is required for immediate to register move");
                let data = if w == 0 {
                    // TODO(kevin): signed
                    Data::Imm8(*lo)
                } else {
                    let byte = self
                        .fetch_byte()
                        .expect("Expected hi byte for imm16")
                        .unwrap();
                    let imm = ((byte as u16) << 8) | (*lo as u16);
                    Data::Imm16(imm)
                };
                Some(Instr::Mov(Operand::R(dst), Operand::Imm(data)))
            }
            _ => None,
        }
    }

    fn bytes_to_dst_src(&mut self, hi: &u8, lo: &u8) -> (Operand, Operand) {
        let d = (hi >> 1) & 0x1;
        let w = hi & 0x1;
        let mode = lo >> 6;
        let reg = (lo >> 3) & 0x7;
        let rm = lo & 0x7;
        let reg_op =
            Operand::R(Registers::decode(&reg, &w).expect("from_to_reg_mem requires valid reg"));
        let rm_op = self.mode(&rm, &mode, Some(&w));
        if d == 1 {
            (reg_op, rm_op)
        } else {
            (rm_op, reg_op)
        }
    }

    fn decode_6bit_opcode(&mut self, hi: &u8, lo: &u8) -> Option<Instr> {
        let opcode = hi >> 2;
        match opcode {
            0b100_010 => {
                let (dst, src) = self.bytes_to_dst_src(hi, lo);
                Some(Instr::Mov(dst, src))
            }
            0b000_000 => {
                let (dst, src) = self.bytes_to_dst_src(hi, lo);
                Some(Instr::Add(dst, src))
            }
            0b001_010 => {
                let (dst, src) = self.bytes_to_dst_src(hi, lo);
                Some(Instr::Sub(dst, src))
            }
            0b001_110 => {
                let (dst, src) = self.bytes_to_dst_src(hi, lo);
                Some(Instr::Cmp(dst, src))
            }
            0b100_000 => {
                // Immediate to Register/Memory
                let s = (hi >> 1) & 1;
                let w = hi & 1;
                let mode = (lo >> 6) & 0b11;
                let alu_op = (lo >> 3) & 0b111;
                let rm = lo & 0b111;

                let dst = self.mode(&rm, &mode, Some(&w));
                let data = if s == 1 {
                    // Sign-extend 8-bit Immediate to 16-bit
                    if w == 1 {
                        let byte = self
                            .fetch_byte()
                            .expect("Expected lo byte for imm8")
                            .unwrap();

                        Data::SignedImm16(byte as i8 as i16)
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
                    Data::Imm16((hi_imm as u16) << 8 | (lo_imm as u16))
                } else {
                    let lo_imm = self
                        .fetch_byte()
                        .expect("Expected lo byte for imm8")
                        .unwrap();
                    Data::Imm8(lo_imm)
                };

                match alu_op {
                    0b000 => Some(Instr::Add(dst, Operand::Imm(data))),
                    0b101 => Some(Instr::Sub(dst, Operand::Imm(data))),
                    0b111 => Some(Instr::Cmp(dst, Operand::Imm(data))),
                    _ => panic!("Not supported."),
                }
            }
            _ => None,
        }
    }

    fn decode_7bit_opcode(&mut self, hi: &u8, lo: &u8) -> Option<Instr> {
        let opcode = hi >> 1;
        match opcode {
            0b0000010 => {
                // Immediate to accumulator (add)
                let w = hi & 1;
                let (dst, src) = self.imm2acc(lo, &w);
                Some(Instr::Add(dst, src))
            }
            0b0010110 => {
                let w = hi & 1;
                let (dst, src) = self.imm2acc(lo, &w);
                Some(Instr::Sub(dst, src))
            }
            0b0011110 => {
                let w = hi & 1;
                let (dst, src) = self.imm2acc(lo, &w);
                Some(Instr::Cmp(dst, src))
            }
            0b1100011 => {
                // Immediate to register/memory
                // mov [1 1 0 0 0 1 1 w | mod 0 0 0 r/m | disp-lo | disp-hi | data | data if w == 1]
                let w = hi & 1;
                let mode = (lo >> 6) & 0x7;
                let rm = lo & 0x7;
                let dst = self.mode(&rm, &mode, Some(&w));
                let src = if w == 1 {
                    Operand::Imm(Data::Imm16(self.disp_16()))
                } else {
                    Operand::Imm(Data::SignedImm16(self.disp_8()))
                };
                Some(Instr::Mov(dst, src))
            }
            0b1010000 => {
                // Memory to accumulator
                let w = hi & 1;
                let (addr, acc) = self.addr_acc(lo, &w);
                Some(Instr::Mov(acc, addr))
            }
            0b1010001 => {
                // Accumulator to memory
                let w = hi & 1;
                let (addr, acc) = self.addr_acc(lo, &w);
                Some(Instr::Mov(addr, acc))
            }
            _ => None,
        }
    }

    fn decode_8bit_opcode(&mut self, hi: &u8, lo: &u8) -> Option<Instr> {
        let x = *lo as i8;
        match hi {
            0b0111_0100 => Some(Instr::Je(x)),
            0b0111_1100 => Some(Instr::Jl(x)),
            0b0111_1110 => Some(Instr::Jle(x)),
            0b0111_0010 => Some(Instr::Jb(x)),
            0b0111_0110 => Some(Instr::Jbe(x)),
            0b0111_1010 => Some(Instr::Jp(x)),
            0b0111_0000 => Some(Instr::Jo(x)),
            0b0111_1000 => Some(Instr::Js(x)),
            0b0111_0101 => Some(Instr::Jne(x)),
            0b0111_1101 => Some(Instr::Jnl(x)),
            0b0111_1111 => Some(Instr::Jnle(x)),
            0b0111_0011 => Some(Instr::Jnb(x)),
            0b0111_0111 => Some(Instr::Jnbe(x)),
            0b0111_1011 => Some(Instr::Jnp(x)),
            0b0111_0001 => Some(Instr::Jno(x)),
            0b0111_1001 => Some(Instr::Jns(x)),
            0b1110_0010 => Some(Instr::Loop(x)),
            0b1110_0001 => Some(Instr::Loopz(x)),
            0b1110_0000 => Some(Instr::LoopNz(x)),
            0b1110_0011 => Some(Instr::Jcxz(x)),
            0b1000_1110 => {
                // TODO(kevin): move these mode bit extractions into a method
                // R/M to SR
                // mod 0 SR r/m disp-lo disp-hi
                // w = 1, always 16-bit
                let w = 1;
                let mode = (lo >> 6) & 0x7;
                let rm = lo & 0x7;
                let sr = (lo >> 3) & 0x3;
                let src = self.mode(&rm, &mode, Some(&w));
                let dst = Operand::R(Registers::segreg(&sr));
                Some(Instr::Mov(dst, src))
            }
            0b10001100 => {
                let w = 1;
                let mode = (lo >> 6) & 0x7;
                let rm = lo & 0x7;
                let sr = (lo >> 3) & 0x3;
                let dst = self.mode(&rm, &mode, Some(&w));
                let src = Operand::R(Registers::segreg(&sr));
                Some(Instr::Mov(dst, src))
            }
            _ => None,
        }
    }

    fn mode(&mut self, rm: &u8, mode: &u8, w: Option<&u8>) -> Operand {
        let mut eac = Self::RM[*rm as usize];
        match mode {
            0b00 => {
                // Memory mode (No displacement except R/M = 0b110)
                if *rm == 0b110 {
                    Operand::Imm(Data::Imm16(self.disp_16()))
                } else {
                    Operand::M(Mem(eac))
                }
            }
            0b01 => {
                // Memory mode (8-bit displacement)
                let disp_8 = self.disp_8();
                if disp_8 < 0 {
                    // TODO(kevin): signed print for negative displacement
                    eac.disp8(disp_8);
                    Operand::M(Mem(eac))
                } else {
                    eac.disp8(disp_8);
                    Operand::M(Mem(eac))
                }
            }
            0b10 => {
                // Memory mode (16-bit displacement)
                let disp_16 = self.disp_16();
                // TOOO(kevin): signed disp print for negative
                eac.disp16(disp_16);
                Operand::M(Mem(eac))
            }
            0b11 => {
                assert!(w.is_some());
                Operand::R(Registers::decode(rm, w.unwrap()).unwrap())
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

    fn addr_acc(&mut self, addr_lo: &u8, w: &u8) -> (Operand, Operand) {
        if *w == 1 {
            let addr_hi = self
                .fetch_byte()
                .expect("Accumulator to memory with w=1 requires addr-hi byte")
                .unwrap();
            let addr = Operand::Imm(Data::Imm16((addr_hi as u16) << 8 | (*addr_lo as u16)));
            (addr, Operand::R(Registers::AX))
        } else {
            (
                Operand::Imm(Data::Imm8(*addr_lo)),
                Operand::R(Registers::AL),
            )
        }
    }

    fn imm2acc(&mut self, data: &u8, w: &u8) -> (Operand, Operand) {
        if *w == 1 {
            let data2 = self
                .fetch_byte()
                .expect("Expected data byte for w=1")
                .unwrap();
            let imm16 = ((data2 as u16) << 8) | (*data as u16);
            (Operand::R(Registers::AX), Operand::Imm(Data::Imm16(imm16)))
        } else {
            (
                Operand::R(Registers::AL),
                Operand::Imm(Data::SignedImm8(*data as i8)),
            )
        }
    }

    fn read(&mut self, src: &Operand) -> Value {
        match src {
            Operand::R(reg) => self.registers.read(reg),
            Operand::M(mem) => todo!(),
            Operand::Imm(data) => match data {
                Data::Imm8(d) => Value::U8(*d),
                Data::SignedImm8(d) => Value::I8(*d),
                Data::Imm16(d) => Value::U16(*d),
                Data::SignedImm16(d) => Value::I16(*d),
            },
        }
    }

    fn write(&mut self, dst: &Operand, val: &Value) {
        match dst {
            Operand::R(reg) => self.registers.write(reg, val),
            Operand::M(mem) => todo!(),
            _ => panic!("invalid write: cannot write to immediate"),
        }
    }

    fn exec_mov(&mut self, dst: &Operand, src: &Operand) {
        let src_value = self.read(src);
        // mov ax, 8738 ; ax:0x0->0x2222
        let curr = self.read(dst);
        self.write(dst, &src_value);
        let after = self.read(dst);
        println!("{dst}: {curr}->{after}");
    }

    fn exec(&mut self, instr: &Instr) {
        print!("{instr} ; ");
        match instr {
            Instr::Mov(dst, src) => self.exec_mov(dst, src),
            _ => todo!(),
        }
    }

    pub fn run(&mut self) {
        while let Ok(Some(byte)) = self.fetch_byte() {
            if let Ok(Some(byte2)) = self.fetch_byte() {
                match self.decode(&byte, &byte2) {
                    Some(instr) => {
                        self.exec(&instr);
                    }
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
    let file = File::open(file_path)?;
    let mut cpu = Intel8086::new(file);
    cpu.run();
    println!("{}", cpu.registers);
    Ok(())
}
