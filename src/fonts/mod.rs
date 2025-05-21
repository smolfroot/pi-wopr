pub mod ibm;

pub struct BitmapFont {
    // 128 ASCII characters, each 8x8 pixels
    glyphs: [[u8; 8]; 128],
    // Pre-calculated actual width for each glyph
    widths: [u8; 128],
    // Fixed array of kerning pairs (limited to most important ones)
    // Format: [(first_char, second_char, adjustment), ...]
    kerning_pairs: [(char, char, i8); 32],
    kerning_count: usize, // Number of actual kerning pairs
}

impl BitmapFont {
    fn new(glyph_data: &[[u8; 8]; 128]) -> Self {
        let widths = Self::calculate_glyph_widths(&glyph_data);

        // Initialize with empty kerning table
        Self {
            glyphs: *glyph_data,
            widths,
            kerning_pairs: [(0 as char, 0 as char, 0); 32],
            kerning_count: 0,
        }
    }

    // Initialize with some kerning pairs (call during initialization, not runtime)
    pub fn init_kerning(&mut self, pairs: &[(char, char, i8)]) {
        let count = core::cmp::min(pairs.len(), self.kerning_pairs.len());
        for i in 0..count {
            self.kerning_pairs[i] = pairs[i];
        }
        self.kerning_count = count;
    }

    // Get kerning adjustment for a pair of characters
    pub fn get_kerning(&self, first: char, second: char) -> i8 {
        for i in 0..self.kerning_count {
            let (pair_first, pair_second, adjustment) = self.kerning_pairs[i];
            if pair_first == first && pair_second == second {
                return adjustment;
            }
        }
        0 // No kerning pair found
    }

    // Calculate text width with kerning
    pub fn calculate_text_width(&self, text: &str) -> usize {
        let mut total_width = 0;
        let mut prev_char: Option<char> = None;

        for current_char in text.chars() {
            let char_code = current_char as usize;
            if char_code >= 128 {
                continue;
            }

            // Add current character width
            total_width += self.widths[char_code] as usize;

            // Apply kerning if we have a previous character
            if let Some(prev) = prev_char {
                let kerning = self.get_kerning(prev, current_char);
                total_width = (total_width as isize + kerning as isize) as usize;
            }

            prev_char = Some(current_char);
        }

        total_width
    }

    // Draw text to a buffer with kerning
    pub fn draw_text(
        &self,
        text: &str,
        buffer: &mut [u8],
        buffer_width: usize,
        x: usize,
        y: usize,
    ) -> usize {
        let mut cursor_x = x;
        let mut prev_char: Option<char> = None;

        for current_char in text.chars() {
            let char_code = current_char as usize;
            if char_code >= 128 {
                continue;
            }

            // Apply kerning with previous character
            if let Some(prev) = prev_char {
                let kerning = self.get_kerning(prev, current_char);
                cursor_x = (cursor_x as isize + kerning as isize) as usize;
            }

            // Draw character
            self.draw_char(char_code, buffer, buffer_width, cursor_x, y);

            // Move cursor by character width
            cursor_x += self.widths[char_code] as usize;
            prev_char = Some(current_char);
        }

        cursor_x - x // Return total width drawn
    }

    // Draw a single character
    fn draw_char(
        &self,
        char_code: usize,
        buffer: &mut [u8],
        buffer_width: usize,
        x: usize,
        y: usize,
    ) {
        for row in 0..8 {
            let glyph_row = self.glyphs[char_code][row];
            for col in 0..self.widths[char_code] {
                if (glyph_row & (1 << (7 - col))) != 0 {
                    let pixel_x = x + col as usize;
                    let pixel_y = y + row;
                    let index = pixel_y * buffer_width + pixel_x;

                    if index < buffer.len() {
                        buffer[index] = 1; // Set pixel
                    }
                }
            }
        }
    }

    // Function to determine actual width of each character
    pub fn calculate_glyph_widths(glyphs: &[[u8; 8]; 128]) -> [u8; 128] {
        let mut widths = [0u8; 128];

        for (i, glyph) in glyphs.iter().enumerate() {
            let mut width = 0;

            // Find rightmost used column in the glyph
            for row in glyph {
                let mut row_width = 0;
                let mut mask = 0x80; // Start at leftmost bit

                for col in 0..8 {
                    if (row & mask) != 0 {
                        row_width = col + 1;
                    }
                    mask >>= 1;
                }

                if row_width > width {
                    width = row_width;
                }
            }

            // Add 1 pixel spacing by default, but not less than 2 pixels wide
            widths[i] = core::cmp::max(width + 1, 2);
        }

        widths
    }
}
