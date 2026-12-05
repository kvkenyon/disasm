use std::env;
use std::fs;

use std::io::{BufWriter, Write};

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
    while let Some(&byte) = iter.next() {
        let opcode = byte >> 2;
        match opcode {
            // MOV (0b010001)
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

                    match mod_field_encoding(&mode, &reg, &rm, &w, &d) {
                        Ok((dst, src)) => writeln!(writer, "mov {dst}, {src}")?,
                        _ => panic!("Invalid mod/reg field"),
                    }
                } else {
                    panic!("Missing byte2 for MOV");
                }
            }
            _ => println!("UNKNOWN"),
        }
    }

    Ok(())
}

fn mod_field_encoding(
    mode: &u8,
    reg: &u8,
    rm: &u8,
    w: &u8,
    d: &u8,
) -> Result<(String, String), Box<dyn std::error::Error + 'static>> {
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
        0b01 => {
            // Memory Mode (8-bit displacement)
            panic!("Not supported.")
        }
        0b10 => {
            // Memory Mode (16-bit displacement)
            panic!("Not supported.")
        }
        _ => panic!("Invalid MOD field"),
    }
}

fn reg_field_encoding(reg: &u8, w: &u8) -> Result<String, Box<dyn std::error::Error + 'static>> {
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
