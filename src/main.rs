use std::env;
use std::fs;

use std::io::{BufWriter, Write};
use std::iter::Peekable;

/*
 *
 * Disassembler for Intel 8086
 *
 * TODO(kevin): Add proper error handling
 *
 */

fn main() -> Result<(), Box<dyn std::error::Error + 'static>> {
    let args: Vec<String> = env::args().collect();

    let file_path = &args[1];

    let out_file_path = format!("{file_path}.asm");

    let data: Vec<u8> = fs::read(file_path)?;

    let mut iter = data.iter().peekable();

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

    // 4-bit opcode
    // 1 0 1 1 w reg (Immediate to Register)
    // 6-bit opcode
    // 1 0 0 0 1 0 d w (Reg/Mem to/from Reg)
    while let Some(&byte) = iter.next() {
        let opcode = decode_opcode(byte);
        match opcode {
            // mov (1 0 0 0 1 0)
            0x22 => {
                // d == 1 -> REG is dest
                // d == 0 -> REG is src
                let d = (byte >> 1) & 0x1;

                // w == 1 -> word
                // w == 0 -> byte
                let w = byte & 0x1;

                if let Some(&byte2) = iter.next() {
                    let mode = byte2 >> 6;

                    let reg = (byte2 >> 3) & 0x7;
                    let rm = byte2 & 0x7;

                    match mod_field_encoding(&mut iter, &mode, &reg, &rm, &w, &d) {
                        Ok((dst, src)) => writeln!(writer, "mov {dst}, {src}")?,
                        _ => panic!("Invalid mod/reg field"),
                    }
                } else {
                    panic!("Missing byte2 for MOV");
                }
            }
            // Immediate to Register
            0xB => {
                let w = (byte >> 3) & 0x1;
                let reg = byte & 0x7;
                let dst = reg_field_encoding(&reg, &w).unwrap();
                let lo = *iter.next().expect("expected low byte");
                if w == 1 {
                    let hi = *iter.next().expect("expected high byte");
                    let imm = ((hi as u16) << 8 | (lo as u16)) as i16;
                    writeln!(writer, "mov {dst}, {imm}")?
                } else {
                    let imm = lo as i8;
                    writeln!(writer, "mov {dst}, {imm}")?
                }
            }
            _ => println!("UNKNOWN"),
        }
    }

    Ok(())
}

fn decode_opcode(byte: u8) -> u8 {
    let hi = byte >> 4;
    if hi == 0b1011 { hi } else { byte >> 2 }
}

fn mod_field_encoding<'a, I>(
    iter: &mut Peekable<I>,
    mode: &u8,
    reg: &u8,
    rm: &u8,
    w: &u8,
    d: &u8,
) -> Result<(String, String), Box<dyn std::error::Error + 'static>>
where
    I: Iterator<Item = &'a u8>,
{
    match mode {
        0b11 => {
            // Register Mode (No displacement)
            let (src, dst) = if *d == 1 {
                (reg_field_encoding(reg, w), reg_field_encoding(rm, w))
            } else {
                (reg_field_encoding(rm, w), reg_field_encoding(reg, w))
            };

            match (&src, &dst) {
                (Ok(reg1), Ok(reg2)) => Ok((reg1.clone(), reg2.clone())),
                _ => panic!("missing a register"),
            }
        }
        0b00 => match rm {
            // Memory Mode (No displacement)
            0b000 => src_dst_mem_reg(d, w, reg, "bx + si".to_string()),
            0b001 => src_dst_mem_reg(d, w, reg, "bx + di".to_string()),
            0b010 => src_dst_mem_reg(d, w, reg, "bp + si".to_string()),
            0b011 => src_dst_mem_reg(d, w, reg, "bp + di".to_string()),
            0b100 => src_dst_mem_reg(d, w, reg, "si".to_string()),
            0b101 => src_dst_mem_reg(d, w, reg, "di".to_string()),
            0b110 => {
                let lo = *iter.next().expect("expected low byte");
                let hi = *iter.next().expect("expected high byte");
                let dir_addr = (hi as u16) << 8 | (lo as u16);
                src_dst_mem_reg(d, w, reg, dir_addr.to_string())
            }
            0b111 => src_dst_mem_reg(d, w, reg, "bx".to_string()),
            _ => panic!("invalid R/M value"),
        },
        0b01 => {
            let lo = *iter.next().expect("expected low byte");
            match rm {
                // Memory Mode (8-bit displacement)
                0b000 => src_dst_mem_reg(d, w, reg, format!("bx + si + {lo}")),
                0b001 => src_dst_mem_reg(d, w, reg, format!("bx + di + {lo}")),
                0b010 => src_dst_mem_reg(d, w, reg, format!("bp + si + {lo}")),
                0b011 => src_dst_mem_reg(d, w, reg, format!("bp + di + {lo}")),
                0b100 => src_dst_mem_reg(d, w, reg, format!("si + {lo}")),
                0b101 => src_dst_mem_reg(d, w, reg, format!("di + {lo}")),
                0b110 => src_dst_mem_reg(d, w, reg, format!("bp + {lo}")),
                0b111 => src_dst_mem_reg(d, w, reg, format!("bx + {lo}")),
                _ => panic!("invalid R/M value"),
            }
        }
        0b10 => {
            // Memory Mode (16-bit displacement)
            // TODO(kevin): Add memory mode with displacement
            let lo = *iter.next().expect("expected low byte");
            let hi = *iter.next().expect("expected high byte");
            let ea = (hi as u16) << 8 | (lo as u16);
            match rm {
                // Memory Mode (8-bit displacement)
                0b000 => src_dst_mem_reg(d, w, reg, format!("bx + si + {ea}")),
                0b001 => src_dst_mem_reg(d, w, reg, format!("bx + di + {ea}")),
                0b010 => src_dst_mem_reg(d, w, reg, format!("bp + si + {ea}")),
                0b011 => src_dst_mem_reg(d, w, reg, format!("bp + di + {ea}")),
                0b100 => src_dst_mem_reg(d, w, reg, format!("si + {ea}")),
                0b101 => src_dst_mem_reg(d, w, reg, format!("di + {ea}")),
                0b110 => src_dst_mem_reg(d, w, reg, format!("bp + {ea}")),
                0b111 => src_dst_mem_reg(d, w, reg, format!("bx + {ea}")),
                _ => panic!("invalid R/M value"),
            }
        }
        _ => panic!("Invalid MOD field"),
    }
}

fn src_dst_mem_reg(
    d: &u8,
    w: &u8,
    reg: &u8,
    ea: String,
) -> Result<(String, String), Box<dyn std::error::Error + 'static>> {
    let (src, dst) = if *d == 1 {
        (reg_field_encoding(reg, w), Ok(format!("[{ea}]")))
    } else {
        (Ok(format!("[{ea}]")), reg_field_encoding(reg, w))
    };

    match (&src, &dst) {
        // TODO(kevin): Rename reg mem
        (Ok(reg1), Ok(reg2)) => Ok((reg1.clone(), reg2.clone())),
        _ => panic!("missing something"),
    }
}

fn reg_field_encoding(reg: &u8, w: &u8) -> Result<String, Box<dyn std::error::Error + 'static>> {
    // TODO(kevin): find a cleaner way to extract the registers.
    match reg {
        0x0 => {
            if w == &0x0u8 {
                Ok(String::from("al"))
            } else {
                Ok(String::from("ax"))
            }
        }
        0x1 => {
            if w == &0x0u8 {
                Ok(String::from("cl"))
            } else {
                Ok(String::from("cx"))
            }
        }
        0x2 => {
            if w == &0x0u8 {
                Ok(String::from("dl"))
            } else {
                Ok(String::from("dx"))
            }
        }
        0x3 => {
            if w == &0x0u8 {
                Ok(String::from("bl"))
            } else {
                Ok(String::from("bx"))
            }
        }
        0x4 => {
            if w == &0x0u8 {
                Ok(String::from("ah"))
            } else {
                Ok(String::from("sp"))
            }
        }
        0x5 => {
            if w == &0x0u8 {
                Ok(String::from("ch"))
            } else {
                Ok(String::from("bp"))
            }
        }
        0x6 => {
            if w == &0x0u8 {
                Ok(String::from("dh"))
            } else {
                Ok(String::from("si"))
            }
        }
        0x7 => {
            if w == &0x0u8 {
                Ok(String::from("bh"))
            } else {
                Ok(String::from("di"))
            }
        }
        _ => {
            panic!("Incorrect reg value.");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decode_mov_register_to_register_byte_one() {
        let byte = 0b10001001u8;
        assert_eq!(decode_opcode(byte), 0x22);
    }

    #[test]
    fn decode_mov_immediate_to_register_opcode() {
        let byte = 0b1011_1000u8;
        assert_eq!(decode_opcode(byte), 0xB);
    }

    #[test]
    fn neg_12() {
        let x = 0b1111_0100u8;
        assert_eq!(x, 244);
        assert_eq!(x as i8, -12);
    }
}
