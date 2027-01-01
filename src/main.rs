use macroquad::prelude::*;
mod constants;
mod helpers;
mod structures;

use constants::*;
use helpers::window_conf;
use structures::{Game, UI, parse_engine_command};

#[macroquad::main(window_conf)]
async fn main() {
    let engine_command = match parse_engine_command(std::env::args().skip(1)) {
        Ok(command) => command,
        Err(error) => {
            eprintln!("{error}");
            std::process::exit(2);
        }
    };
    let mut game = Game::new(engine_command);
    let mut ui = UI::new();
    set_default_filter_mode(FilterMode::Nearest);
    let mut ui_font = load_ttf_font_from_bytes(include_bytes!("../assets/JBMono.ttf"))
        .expect("failed to load the bundled JB Mono font");
    ui_font.set_filter(FilterMode::Linear);
    let board_texture = Texture2D::from_file_with_format(
        include_bytes!("../assets/chess_boards.png"),
        Some(ImageFormat::Png),
    );
    board_texture.set_filter(FilterMode::Nearest);
    let piece_texture = Texture2D::from_file_with_format(
        include_bytes!("../assets/chess_pieces.png"),
        Some(ImageFormat::Png),
    );
    piece_texture.set_filter(FilterMode::Nearest);

    loop {
        if ui.is_in_menu() {
            clear_background(COLOR_FG);
            ui.show_menu(&mut game, &ui_font, &piece_texture);
        } else {
            clear_background(COLOR_BG);
            game.show(&board_texture, &piece_texture);
            game.mouse_handling();
            ui.show_game_ui(&mut game, &ui_font, &piece_texture);
        }

        next_frame().await;
    }
}
