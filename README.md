<h1 align="center"> chess-rs </h1>

<p align="center">
A chess game written in Rust with Macroquad, using the chess crate for game rules and Pleco for engine play.
</p>

## Progress

- [x] Chessboard and piece rendering.
- [x] Legal move generation, move highlighting, and drag-and-drop.
- [x] SAN move history, undo, and game reset.
- [x] Player-vs-player and player-vs-engine modes.
- [x] Engine difficulty and player-color selection.
- [x] Checkmate, stalemate, and turn status.

## Run

```sh
cargo run
```

Use any UCI-compatible engine by passing its executable and arguments:

```sh
cargo run -- --engine-command="~/.local/bin/maia3-uci --model maia3-5m --no-use-amp"
```

## Images

### Menu

![Game setup menu](./img/menu.png)

### Game

![Chess game](./img/game.png)
