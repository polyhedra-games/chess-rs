use crate::constants::*;
use chess::{Color as ChessColor, Piece};
use macroquad::prelude::*;

pub fn draw_piece_sprite(
    texture: &Texture2D,
    piece: Piece,
    color: ChessColor,
    x: f32,
    y: f32,
    size: f32,
) {
    draw_piece_sprite_tinted(texture, piece, color, x, y, size, WHITE);
}

pub fn draw_piece_sprite_tinted(
    texture: &Texture2D,
    piece: Piece,
    color: ChessColor,
    x: f32,
    y: f32,
    size: f32,
    tint: Color,
) {
    let column = match piece {
        Piece::King => 0,
        Piece::Queen => 1,
        Piece::Rook => 2,
        Piece::Bishop => 3,
        Piece::Knight => 4,
        Piece::Pawn => 5,
    };
    let row = if color == ChessColor::White {
        0.0
    } else {
        PIECE_SPRITE_SIZE
    };
    draw_texture_ex(
        texture,
        x,
        y,
        tint,
        DrawTextureParams {
            dest_size: Some(vec2(size, size)),
            source: Some(Rect::new(
                column as f32 * PIECE_SPRITE_SIZE,
                row,
                PIECE_SPRITE_SIZE,
                PIECE_SPRITE_SIZE,
            )),
            ..Default::default()
        },
    );
}

pub fn window_conf() -> Conf {
    Conf {
        window_title: "Chess".to_string(),
        window_width: WINDOW_WIDTH,
        window_height: WINDOW_HEIGHT,
        window_resizable: false,
        ..Default::default()
    }
}

pub fn draw_rounded_rect(x: f32, y: f32, w: f32, h: f32, radius: f32, color: Color) {
    draw_rectangle(x + radius, y, w - 2.0 * radius, h, color);
    draw_rectangle(x, y + radius, w, h - 2.0 * radius, color);
    draw_circle(x + radius, y + radius, radius, color);
    draw_circle(x + w - radius, y + radius, radius, color);
    draw_circle(x + radius, y + h - radius, radius, color);
    draw_circle(x + w - radius, y + h - radius, radius, color);
}
