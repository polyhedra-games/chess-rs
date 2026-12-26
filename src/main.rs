use chess::{Board, MoveGen};
use macroquad::prelude::*;

#[macroquad::main("Chess-rs")]
async fn main() {
    let legal_moves = MoveGen::new_legal(&Board::default()).count();
    loop {
        clear_background(Color::from_hex(0x282828));
        draw_text("CHESS-RS", 32.0, 64.0, 32.0, Color::from_hex(0xf2e5bc));
        draw_text(
            &format!("Starting position: {legal_moves} legal moves"),
            32.0,
            96.0,
            18.0,
            Color::from_hex(0x689d6a),
        );
        next_frame().await;
    }
}
