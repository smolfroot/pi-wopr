pub mod cp437;

// Const function to calculate glyph width at compile time
const fn calculate_glyph_width(glyph: &[u8; 8]) -> u8 {
    let mut width = 0;

    // Find rightmost used column in the glyph
    let mut row_idx = 0;
    while row_idx < 8 {
        let row = glyph[row_idx];
        let mut row_width = 0;
        let mut mask = 0x80; // Start at leftmost bit

        let mut col = 0;
        while col < 8 {
            if (row & mask) != 0 {
                row_width = col + 1;
            }
            mask >>= 1;
            col += 1;
        }

        if row_width > width {
            width = row_width;
        }
        row_idx += 1;
    }

    // Add 1 pixel spacing by default, but not less than 2 pixels wide
    if width + 1 > 2 {
        width + 1
    } else {
        2
    }
}

// Const function to generate all character widths
const fn generate_char_widths(glyphs: &[[u8; 8]; 256]) -> [u8; 256] {
    let mut widths = [0u8; 256];
    let mut i = 0;

    while i < 256 {
        let glyph = glyphs[i];
        widths[i] = calculate_glyph_width(&glyph);
        i += 1;
    }

    widths
}

pub struct BitmapFont {
    get_glyph: fn(&char) -> [u8; 8],
    get_width: fn(&char) -> u8,
    get_kerning: fn(char, char) -> i8,
}

impl BitmapFont {
    fn get_glyph(&self, c: &char) -> [u8; 8] {
        (self.get_glyph)(c)
    }

    fn get_width(&self, c: &char) -> u8 {
        (self.get_width)(c)
    }

    fn get_kerning(&self, first: char, second: char) -> i8 {
        (self.get_kerning)(first, second)
    }

    // Draw text to a buffer with kerning
    pub fn draw_text(
        &self,
        text: &str,
        buffer: &mut [[u8; 8]],
        displays_wide: usize,
        x: usize,
        y: usize,
    ) -> usize {
        let mut cursor_x = x;
        let mut prev_char: Option<char> = None;

        for current_char in text.chars() {
            if let Some(prev) = prev_char {
                let kerning = self.get_kerning(prev, current_char);
                cursor_x = (cursor_x as isize + kerning as isize) as usize;
            }

            // Draw character (limited to 8 columns)
            self.draw_char(&current_char, buffer, displays_wide, cursor_x, y);

            // But advance cursor by full width (including spacing)
            cursor_x += self.get_width(&current_char) as usize;
            prev_char = Some(current_char);
        }

        cursor_x - x
    }

    // Draw a single character
    fn draw_char(
        &self,
        c: &char,
        buffer: &mut [[u8; 8]],
        displays_wide: usize,
        x: usize,
        y: usize,
    ) {
        let glyph = self.get_glyph(c);
        let advance_width = self.get_width(c); // Can be 9 for spacing

        // But we can only draw 8 columns from an 8-bit glyph
        let draw_width = core::cmp::min(advance_width, 8);

        for row in 0..8 {
            let glyph_row = glyph[row];

            // Only draw what actually exists in the glyph data
            for col in 0..draw_width {
                if (glyph_row & (1 << (7 - col))) != 0 {
                    let pixel_x = x + col as usize;
                    let pixel_y = y + row;

                    let display_x = pixel_x / 8;
                    let bit_pos = pixel_x % 8;

                    if display_x < displays_wide && pixel_y < 8 && display_x < buffer.len() {
                        buffer[display_x][pixel_y] |= 1 << (7 - bit_pos);
                    }
                }
            }
        }
    }
}
