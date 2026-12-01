use std::collections::HashSet;
use std::io::{stdout, Write};

use crate::day06::Dirs;
use ab_glyph::{FontArc, PxScale};
use image::{Rgb, RgbImage};
use imageproc::drawing::draw_text_mut;

const WINDOW_WIDTH: usize = 50;
const WINDOW_HEIGHT: usize = 30;
const SCROLL_MARGIN_H: usize = WINDOW_WIDTH / 3;
const SCROLL_MARGIN_V: usize = WINDOW_HEIGHT / 3;

struct ViewportState {
    offset_x: usize,
    offset_y: usize,
    board_width: usize,
    board_height: usize,
}

impl ViewportState {
    fn new(board_width: usize, board_height: usize) -> Self {
        Self {
            offset_x: 0,
            offset_y: 0,
            board_width,
            board_height,
        }
    }

    fn update_position(&mut self, current: (usize, usize)) {
        let rel_x = current.1.saturating_sub(self.offset_x);
        let rel_y = current.0.saturating_sub(self.offset_y);

        if rel_x < SCROLL_MARGIN_H {
            self.offset_x = current.1.saturating_sub(SCROLL_MARGIN_H);
        } else if rel_x >= WINDOW_WIDTH - SCROLL_MARGIN_H {
            self.offset_x = current
                .1
                .saturating_sub(WINDOW_WIDTH - SCROLL_MARGIN_H)
                .min(self.board_width.saturating_sub(WINDOW_WIDTH));
        }

        if rel_y < SCROLL_MARGIN_V {
            self.offset_y = current.0.saturating_sub(SCROLL_MARGIN_V);
        } else if rel_y >= WINDOW_HEIGHT - SCROLL_MARGIN_V {
            self.offset_y = current
                .0
                .saturating_sub(WINDOW_HEIGHT - SCROLL_MARGIN_V)
                .min(self.board_height.saturating_sub(WINDOW_HEIGHT));
        }
    }

    fn get_bounds(&self) -> (usize, usize) {
        (self.offset_y, self.offset_x)
    }
}

pub struct BoardPrinter {
    viewport: ViewportState,
    font: FontArc,
}

impl BoardPrinter {
    pub fn new(board_width: usize, board_height: usize) -> Self {
        let font_data: &[u8] = include_bytes!("assets/mononoki-Regular.ttf");
        let font = FontArc::try_from_slice(font_data).expect("Error loading font");

        Self {
            viewport: ViewportState::new(board_width, board_height),
            font,
        }
    }

    pub fn print_board(
        &mut self,
        board: &Vec<Vec<char>>,
        visited: &HashSet<(usize, usize)>,
        current: (usize, usize),
        direction: &Dirs,
        frame_number: usize,
    ) {
        let font_size = 40.0;
        let scale = PxScale::from(font_size);
        let character_width = font_size as u32;
        let padding = 5;
        let line_height = (font_size * 1.2) as u32;

        self.viewport.update_position(current);
        let (start_row, start_col) = self.viewport.get_bounds();

        let visible_width = (WINDOW_WIDTH * (character_width + padding) as usize) as u32;
        let visible_height = (WINDOW_HEIGHT * line_height as usize) as u32;
        let mut img = RgbImage::new(visible_width, visible_height);

        // Fill background
        for pixel in img.pixels_mut() {
            *pixel = Rgb([15, 15, 35]);
        }

        // Only draw the visible portion of the board
        for window_i in 0..WINDOW_HEIGHT {
            for window_j in 0..WINDOW_WIDTH {
                let board_i = start_row + window_i;
                let board_j = start_col + window_j;

                if board_i < board.len() && board_j < board[0].len() {
                    let ch = board[board_i][board_j];
                    let x = (window_j * (character_width + padding) as usize) as i32;
                    let y = (window_i * line_height as usize) as i32;

                    let (display_char, color) = if (board_i, board_j) == current {
                        let guard = match direction {
                            Dirs::Up => '^',
                            Dirs::Down => 'V',
                            Dirs::Left => '<',
                            Dirs::Right => '>',
                        };
                        (guard, Rgb([255, 255, 102]))
                    } else if visited.contains(&(board_i, board_j)) {
                        ('x', Rgb([0, 204, 0]))
                    } else {
                        (ch, Rgb([204, 204, 204]))
                    };

                    let char_x = x + ((character_width - font_size as u32) / 2) as i32;
                    let char_y = y;

                    draw_text_mut(
                        &mut img,
                        color,
                        char_x,
                        char_y,
                        scale,
                        &self.font,
                        &display_char.to_string(),
                    );
                }
            }
        }

        let frame_name = format!("output/day06/frame_{:05}.png", frame_number);
        img.save(frame_name).expect("Failed to save image");
        print!(
            "\rGenerating frame: {:4} ({:04.1}%)",
            frame_number,
            frame_number as f32 / 5452.0 * 100.0
        );
        stdout().flush().unwrap();
    }
}
