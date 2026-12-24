#![allow(dead_code, unused_variables)]

use std::fs::File;
use std::io::{self, BufReader, Bytes, Read};

struct Sim86Decoder {
    bytes: Bytes<BufReader<File>>,
}

impl Sim86Decoder {
    fn new(file: File) -> Self {
        Self {
            bytes: BufReader::new(file).bytes(),
        }
    }

    fn fetch_byte(&mut self) -> io::Result<Option<u8>> {
        self.bytes.next().transpose()
    }

    fn decode_add(&mut self, b0: u8) {}
    fn decode_adc(&mut self, b0: u8) {}
    fn decode_sbb(&mut self, b0: u8) {}
    fn decode_sub(&mut self, b0: u8) {}
    fn decode_and(&mut self, b0: u8) {}
    fn decode_or(&mut self, b0: u8) {}
    fn decode_xor(&mut self, b0: u8) {}
    fn decode_cmp(&mut self, b0: u8) {}
    fn decode_alu_immed(&mut self, b0: u8) {}
    fn decode_inc(&mut self, b0: u8) {}
    fn decode_dec(&mut self, b0: u8) {}
    fn decode_push_pop_reg(&mut self, b0: u8) {}
    fn decode_jcc(&mut self, b0: u8) {}
    fn decode_bcd(&mut self, b0: u8) {}
    fn decode_test(&mut self, b0: u8) {}
    fn decode_xchg(&mut self, b0: u8) {}
    fn decode_mov(&mut self, b0: u8) {}
    fn decode_lea(&mut self, b0: u8) {}
    fn decode_pop_rm(&mut self, b0: u8) {}
    fn decode_cbw(&mut self, b0: u8) {}
    fn decode_cwd(&mut self, b0: u8) {}
    fn decode_call(&mut self, b0: u8) {}
    fn decode_wait(&mut self, b0: u8) {}
    fn decode_pushf(&mut self, b0: u8) {}
    fn decode_popf(&mut self, b0: u8) {}
    fn decode_sahf(&mut self, b0: u8) {}
    fn decode_lahf(&mut self, b0: u8) {}
    fn decode_mov_mem_acc(&mut self, b0: u8) {}
    fn decode_movs(&mut self, b0: u8) {}
    fn decode_cmps(&mut self, b0: u8) {}
    fn decode_stos(&mut self, b0: u8) {}
    fn decode_lods(&mut self, b0: u8) {}
    fn decode_scas(&mut self, b0: u8) {}
    fn decode_mov_imm_reg(&mut self, b0: u8) {}
    fn decode_ret(&mut self, b0: u8) {}
    fn decode_les(&mut self, b0: u8) {}
    fn decode_lds(&mut self, b0: u8) {}
    fn decode_mov_imm_rm(&mut self, b0: u8) {}
    fn decoe_int(&mut self, b0: u8) {}
    fn decode_into(&mut self, b0: u8) {}
    fn decode_iret(&mut self, b0: u8) {}
    fn decode_shift(&mut self, b0: u8) {}
    fn decode_aam(&mut self, b0: u8) {}
    fn decode_aad(&mut self, b0: u8) {}
    fn decode_xlat(&mut self, b0: u8) {}
    fn decode_esc(&mut self, b0: u8) {}
    fn decode_loop_jcxz(&mut self, b0: u8) {}
    fn decode_in(&mut self, b0: u8) {}
    fn decode_out(&mut self, b0: u8) {}
    fn decode_jmp(&mut self, b0: u8) {}
    fn decode_lock(&mut self, b0: u8) {}
    fn decode_rep(&mut self, b0: u8) {}
    fn decode_hlt(&mut self, b0: u8) {}
    fn decode_cmc(&mut self, b0: u8) {}
    fn decode_grp1(&mut self, b0: u8) {}
    fn decode_clc(&mut self, b0: u8) {}
    fn decode_stc(&mut self, b0: u8) {}
    fn decode_cli(&mut self, b0: u8) {}
    fn decode_sti(&mut self, b0: u8) {}
    fn decode_cld(&mut self, b0: u8) {}
    fn decode_std(&mut self, b0: u8) {}
    fn decode_grp2(&mut self, b0: u8) {}

    fn decode(&mut self) {
        // TODO(kevin): Consume segment prefix bytes
        // 0x26 Seg=ES; 0x36 Seg=SS
        // 0x2E Seg=CS; 0x3E Seg=DS
        while let Ok(Some(b0)) = self.fetch_byte() {
            match b0 {
                0x00..=0x05 => self.decode_add(b0),
                0x06..=0x07 => self.decode_push_pop_reg(b0), // es
                0x08..=0x0D => self.decode_or(b0),
                0x0E => self.decode_push_pop_reg(b0), // push cs
                0x10..=0x15 => self.decode_adc(b0),
                0x16..=0x17 => self.decode_push_pop_reg(b0), // ss
                0x18..=0x1D => self.decode_sbb(b0),
                0x20..=0x25 => self.decode_and(b0),
                0x27 => self.decode_bcd(b0), // daa
                0x28..=0x2D => self.decode_sub(b0),
                0x2f => self.decode_bcd(b0), // das
                0x30..=0x35 => self.decode_xor(b0),
                0x37 => self.decode_bcd(b0), // aaa
                0x38..=0x3D => self.decode_cmp(b0),
                0x3F => self.decode_bcd(b0), // aas
                0x40..=0x47 => self.decode_inc(b0),
                0x48..=0x4F => self.decode_dec(b0),
                0x50..=0x57 => self.decode_push_pop_reg(b0), // push
                0x58..=0x5F => self.decode_push_pop_reg(b0), // pop
                0x70..=0x7F => self.decode_jcc(b0),
                0x80..=0x83 => self.decode_alu_immed(b0),
                0x84..=0x85 | 0xA8..=0xA9 => self.decode_test(b0),
                0x86 | 0x87 | 0x90..=0x97 => self.decode_xchg(b0),
                0x88..=0x8C | 0x8E => self.decode_mov(b0),
                0x8D => self.decode_lea(b0),
                0x8F => self.decode_pop_rm(b0),
                0x98 => self.decode_cbw(b0),
                0x99 => self.decode_cwd(b0),
                0x9A | 0xE9 => self.decode_call(b0),
                0x9B => self.decode_wait(b0),
                0x9C => self.decode_pushf(b0),
                0x9D => self.decode_popf(b0),
                0x9E => self.decode_sahf(b0),
                0x9F => self.decode_lahf(b0),
                0xA0..=0xA3 => self.decode_mov_mem_acc(b0),
                0xA4..=0xA5 => self.decode_movs(b0),
                0xA6..=0xA7 => self.decode_cmps(b0),
                0xAA..=0xAB => self.decode_stos(b0),
                0xAC..=0xAD => self.decode_lods(b0),
                0xAE..=0xAF => self.decode_scas(b0),
                0xB0..=0xBF => self.decode_mov_imm_reg(b0),
                0xC2..=0xC3 | 0xCA..=0xCB => self.decode_ret(b0),
                0xC4 => self.decode_les(b0),
                0xC5 => self.decode_lds(b0),
                0xC6..=0xC7 => self.decode_mov_imm_rm(b0),
                0xCC..=0xCD => self.decoe_int(b0),
                0xCE => self.decode_into(b0),
                0xCF => self.decode_iret(b0),
                0xD0..=0xD3 => self.decode_shift(b0),
                0xD4 => self.decode_aam(b0),
                0xD5 => self.decode_aad(b0),
                0xD7 => self.decode_xlat(b0),
                0xD8..=0xDF => self.decode_esc(b0),
                0xE0..=0xE3 => self.decode_loop_jcxz(b0),
                0xE4..=0xE5 | 0xEC..=0xED => self.decode_in(b0),
                0xE6..=0xE7 | 0xEE..=0xEF => self.decode_out(b0),
                0xE9..=0xEB => self.decode_jmp(b0),
                0xF0 => self.decode_lock(b0),
                0xF2..=0xF3 => self.decode_rep(b0),
                0xF4 => self.decode_hlt(b0),
                0xF5 => self.decode_cmc(b0),
                0xF6..=0xF7 => self.decode_grp1(b0),
                0xF8 => self.decode_clc(b0),
                0xF9 => self.decode_stc(b0),
                0xFA => self.decode_cli(b0),
                0xFB => self.decode_sti(b0),
                0xFC => self.decode_cld(b0),
                0xFD => self.decode_std(b0),
                0xFE..=0xFF => self.decode_grp2(b0),
                _ => todo!(),
            }
        }
    }
}
