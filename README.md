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

## 3D web version (three.js)

`web/` holds a browser version built with three.js: a 3D board seen from a tilted camera, the same rules, and a top-5 list saved in the browser. Craft Anything built it in Clean-room mode from the running Rust game. three.js is included locally, so it works offline.

```bash
cd web && python3 main.py
```

That serves the page and opens it in your browser. Any static web server also works; opening `index.html` straight from disk won't, because browsers block JavaScript modules loaded from `file://`.

## Play online

Once GitHub Pages is on (Settings → Pages → Source: GitHub Actions), the web version is at
https://xlambert.github.io/craft-anything-snake/ and redeploys on every push that changes `web/`.
