# Snake

A classic Snake game in Rust (macroquad), built with [Craft Anything](https://github.com/storytold/craft-anything) using Claude Code as the builder, then refined with one follow-up request.

## Play

```bash
cargo run --release
```

- Arrow keys or WASD to steer; eat apples (10 points each), and the snake speeds up as you eat.
- Hitting a wall or yourself ends the game.
- P or Esc pauses; Tab switches between solid walls and wrap-around edges.
- Your top 5 scores are saved between runs.

`./target/release/snake --self-test out.json` plays the core loop and reports each step. `MECHANICS.md` lists the game's numbers.
