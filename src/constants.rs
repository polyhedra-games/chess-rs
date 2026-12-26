use macroquad::prelude::Color;

pub const CELL_SIZE: f32 = 100.0;
pub const BOARD_X: f32 = 25.0;
pub const BOARD_Y: f32 = (WINDOW_HEIGHT as f32 - BOARD_SIZE) / 2.0;
pub const BOARD_SIZE: f32 = CELL_SIZE * 8.0;
pub const BOARD_IMAGE_WIDTH: f32 = BOARD_SIZE;
pub const BOARD_IMAGE_HEIGHT: f32 = BOARD_SIZE;
pub const BOARD_GRID_OFFSET_X: f32 = BOARD_SIZE * 12.0 / 248.0;
pub const BOARD_GRID_OFFSET_Y: f32 = BOARD_SIZE * 12.0 / 248.0;
pub const BOARD_CELL_SIZE: f32 = BOARD_SIZE * 28.0 / 248.0;
pub const BOARD_GRID_X: f32 = BOARD_X + BOARD_GRID_OFFSET_X;
pub const BOARD_GRID_Y: f32 = BOARD_Y + BOARD_GRID_OFFSET_Y;
pub const PIECE_SPRITE_SIZE: f32 = 26.0;
pub const PIECE_DISPLAY_SIZE: f32 = BOARD_CELL_SIZE * 0.9;
pub const WINDOW_WIDTH: i32 = (12.0 * CELL_SIZE) as i32;
pub const WINDOW_HEIGHT: i32 = (8.85 * CELL_SIZE) as i32;

pub const COLOR_BG: Color = Color::from_hex(0x282828);
pub const COLOR_FG: Color = Color::from_hex(0x689d6a);
pub const COLOR_HV: Color = Color::from_hex(0x427b58);
pub const COLOR_BK: Color = Color::from_hex(0x1d2021);
pub const COLOR_WT: Color = Color::from_hex(0xf2e5bc);
pub const COLOR_MV: Color = Color::from_hex(0x8ec07c);
