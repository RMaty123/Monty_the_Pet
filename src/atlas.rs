//! Jednorázové dekódování PNG atlasu do souvislého `Box<[u32]>` (premultiplied ARGB).
//! Během animace nedochází k žádným dalším alokacím na haldě.

use crate::sprites::SpriteFrame;
use png::{ColorType, Decoder};
use std::io::Cursor;

const EMBEDDED_SPRITESHEET: &[u8] = include_bytes!("../assets/monty_pet.png");

pub struct SpriteAtlas {
    width: u32,
    height: u32,
    pixels: Box<[u32]>,
}

impl SpriteAtlas {
    pub fn load_embedded() -> Result<Self, String> {
        let mut decoder = Decoder::new(Cursor::new(EMBEDDED_SPRITESHEET));
        decoder.set_transformations(png::Transformations::normalize_to_color8());
        let mut reader = decoder
            .read_info()
            .map_err(|e| format!("Chyba hlavičky PNG: {e}"))?;

        let mut buf = vec![0u8; reader.output_buffer_size()];
        let info = reader
            .next_frame(&mut buf)
            .map_err(|e| format!("Chyba dekódování PNG: {e}"))?;
        let raw = &buf[..info.buffer_size()];

        let total = (info.width as usize) * (info.height as usize);
        let mut packed = Vec::with_capacity(total);

        match info.color_type {
            ColorType::Rgba => {
                for px in raw.chunks_exact(4) {
                    let (r, g, b, a) = (px[0] as u32, px[1] as u32, px[2] as u32, px[3] as u32);
                    let pr = (r * a + 127) / 255;
                    let pg = (g * a + 127) / 255;
                    let pb = (b * a + 127) / 255;
                    packed.push((a << 24) | (pr << 16) | (pg << 8) | pb);
                }
            }
            ColorType::Rgb => {
                for px in raw.chunks_exact(3) {
                    packed.push(0xFF00_0000 | ((px[0] as u32) << 16) | ((px[1] as u32) << 8) | (px[2] as u32));
                }
            }
            ColorType::GrayscaleAlpha => {
                for px in raw.chunks_exact(2) {
                    let (v, a) = (px[0] as u32, px[1] as u32);
                    let pv = (v * a + 127) / 255;
                    packed.push((a << 24) | (pv << 16) | (pv << 8) | pv);
                }
            }
            ColorType::Grayscale => {
                for &v in raw {
                    let vv = v as u32;
                    packed.push(0xFF00_0000 | (vv << 16) | (vv << 8) | vv);
                }
            }
            ColorType::Indexed => {
                return Err("Indexed PNG není podporováno po normalizaci.".into());
            }
        }

        Ok(Self {
            width: info.width,
            height: info.height,
            pixels: packed.into_boxed_slice(),
        })
    }

    /// Vykreslí vybraný snímek zarovnaný na spodní střed cílového bufferu (`softbuffer`).
    pub fn blit_frame(
        &self,
        dst: &mut [u32],
        dst_w: u32,
        dst_h: u32,
        frame: SpriteFrame,
        scale: f32,
    ) {
        dst.fill(0);
        let draw_w = ((frame.w as f32) * scale).round() as i32;
        let draw_h = ((frame.h as f32) * scale).round() as i32;
        let lift_px = ((frame.lift as f32) * scale).round() as i32;
        if draw_w <= 0 || draw_h <= 0 {
            return;
        }

        let start_x = ((dst_w as i32) - draw_w) / 2;
        let bottom_pad = 6i32;
        let start_y = (dst_h as i32) - bottom_pad - lift_px - draw_h;

        let dst_w_i = dst_w as i32;
        let dst_h_i = dst_h as i32;
        let src_w = self.width as usize;

        for dy in 0..draw_h {
            let py = start_y + dy;
            if py < 0 || py >= dst_h_i {
                continue;
            }
            let sy = frame.y + ((dy as f32) / scale).floor() as u32;
            if sy >= self.height {
                continue;
            }
            let src_row = (sy as usize) * src_w;
            let dst_row = (py as usize) * (dst_w as usize);

            for dx in 0..draw_w {
                let px = start_x + dx;
                if px < 0 || px >= dst_w_i {
                    continue;
                }
                let sx = frame.x + ((dx as f32) / scale).floor() as u32;
                if sx >= self.width {
                    continue;
                }
                let color = self.pixels[src_row + (sx as usize)];
                if (color >> 24) > 8 {
                    dst[dst_row + (px as usize)] = color;
                }
            }
        }
    }
}
