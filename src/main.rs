//! Snake — a classic grid snake game built with macroquad.
//! All numbers that shape play live in the constants below and in MECHANICS.md / mechanics.json.

use macroquad::prelude::*;
use std::collections::VecDeque;
use std::path::PathBuf;

/// Where the top-5 list lives between runs (the usual per-user data folder for each system).
fn high_score_file() -> Option<PathBuf> {
    let env = |k: &str| std::env::var_os(k).filter(|v| !v.is_empty()).map(PathBuf::from);
    let base = if cfg!(target_os = "windows") {
        env("APPDATA")
    } else if cfg!(target_os = "macos") {
        env("HOME").map(|h| h.join("Library").join("Application Support"))
    } else {
        env("XDG_DATA_HOME").or_else(|| env("HOME").map(|h| h.join(".local").join("share")))
    };
    Some(base?.join("snake-game").join("highscores.txt"))
}

fn load_scores(path: &Option<PathBuf>) -> Vec<u32> {
    let mut v: Vec<u32> = path
        .as_ref()
        .and_then(|p| std::fs::read_to_string(p).ok())
        .map(|t| t.lines().filter_map(|l| l.trim().parse().ok()).collect())
        .unwrap_or_default();
    v.sort_unstable_by(|a, b| b.cmp(a));
    v.truncate(HIGH_SCORES_KEPT);
    v
}

fn save_scores(path: &Option<PathBuf>, scores: &[u32]) -> bool {
    let Some(p) = path else { return false };
    if let Some(dir) = p.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let text: String = scores.iter().map(|s| format!("{s}\n")).collect();
    std::fs::write(p, text).is_ok()
}

// ---------- Mechanics (see MECHANICS.md) ----------
const COLS: i32 = 24;
const ROWS: i32 = 20;
const CELL: f32 = 28.0;
const START_LEN: usize = 3;
const START_STEP_MS: f32 = 200.0; // time between moves at the start
const STEP_SPEEDUP_MS: f32 = 7.0; // each food makes moves this much quicker
const MIN_STEP_MS: f32 = 60.0; // fastest the snake can go
const FOOD_POINTS: u32 = 10;
const GROW_PER_FOOD: u32 = 1;
const INPUT_BUFFER: usize = 2; // turns remembered between moves
const DEATH_PAUSE_S: f32 = 0.6;
const HIGH_SCORES_KEPT: usize = 5; // saved top scores, kept between runs // how long the crash flashes before the game-over panel

// ---------- Layout ----------
const MARGIN: f32 = 16.0;
const HUD_H: f32 = 56.0;
const BOARD_W: f32 = COLS as f32 * CELL;
const BOARD_H: f32 = ROWS as f32 * CELL;
const WIN_W: f32 = BOARD_W + MARGIN * 2.0;
const WIN_H: f32 = HUD_H + BOARD_H + MARGIN;

// ---------- Colours ----------
const BG: Color = Color::new(0.07, 0.09, 0.08, 1.0);
const BOARD_A: Color = Color::new(0.13, 0.20, 0.14, 1.0);
const BOARD_B: Color = Color::new(0.15, 0.23, 0.16, 1.0);
const WALL: Color = Color::new(0.35, 0.45, 0.36, 1.0);
const SNAKE_BODY: Color = Color::new(0.45, 0.85, 0.35, 1.0);
const SNAKE_TAIL: Color = Color::new(0.20, 0.55, 0.22, 1.0);
const SNAKE_HEAD: Color = Color::new(0.62, 0.95, 0.45, 1.0);
const FOOD: Color = Color::new(0.93, 0.26, 0.24, 1.0);
const LEAF: Color = Color::new(0.30, 0.70, 0.25, 1.0);
const TEXT: Color = Color::new(0.92, 0.95, 0.90, 1.0);
const DIM: Color = Color::new(0.62, 0.70, 0.62, 1.0);
const GOLD: Color = Color::new(0.98, 0.80, 0.30, 1.0);

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Dir {
    Up,
    Down,
    Left,
    Right,
}

impl Dir {
    fn delta(self) -> (i32, i32) {
        match self {
            Dir::Up => (0, -1),
            Dir::Down => (0, 1),
            Dir::Left => (-1, 0),
            Dir::Right => (1, 0),
        }
    }
    fn opposite(self) -> Dir {
        match self {
            Dir::Up => Dir::Down,
            Dir::Down => Dir::Up,
            Dir::Left => Dir::Right,
            Dir::Right => Dir::Left,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum State {
    Title,
    Playing,
    Paused,
    Dying,
    Over,
    Won,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Action {
    Steer(Dir),
    Confirm,
    Pause,
    ToggleWalls,
}

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn range(&mut self, n: i32) -> i32 {
        (self.next() % n as u64) as i32
    }
}

struct Game {
    snake: VecDeque<(i32, i32)>, // front = head
    dir: Dir,
    queued: VecDeque<Dir>,
    food: (i32, i32),
    grow: u32,
    score: u32,
    best: u32,
    eaten: u32,
    acc: f32,
    state: State,
    state_t: f32,
    wrap: bool,
    demo: bool, // title-screen attract mode, steered by the computer
    rng: Rng,
    new_best: bool,
    scores: Vec<u32>,           // top scores, highest first
    scores_path: Option<PathBuf>,
    new_rank: Option<usize>,    // place of the last game in the list, if it made it
    hud_drawn: Vec<&'static str>,
}

impl Game {
    fn new(seed: u64) -> Game {
        let mut g = Game {
            snake: VecDeque::new(),
            dir: Dir::Right,
            queued: VecDeque::new(),
            food: (0, 0),
            grow: 0,
            score: 0,
            best: 0,
            eaten: 0,
            acc: 0.0,
            state: State::Title,
            state_t: 0.0,
            wrap: false,
            demo: true,
            rng: Rng(seed | 1),
            new_best: false,
            scores: Vec::new(),
            scores_path: None,
            new_rank: None,
            hud_drawn: Vec::new(),
        };
        g.reset();
        g
    }

    fn reset(&mut self) {
        self.snake.clear();
        let (cx, cy) = (COLS / 2 - 3, ROWS / 2);
        for i in 0..START_LEN as i32 {
            self.snake.push_back((cx - i, cy));
        }
        self.dir = Dir::Right;
        self.queued.clear();
        self.grow = 0;
        self.score = 0;
        self.eaten = 0;
        self.acc = 0.0;
        self.new_best = false;
        self.place_food();
    }

    fn use_score_file(&mut self, path: Option<PathBuf>) {
        self.scores_path = path;
        self.scores = load_scores(&self.scores_path);
        self.best = self.scores.first().copied().unwrap_or(0);
    }

    /// Called once when a game ends: put the score in the top list and save it.
    fn record_score(&mut self) {
        self.new_rank = None;
        if self.demo || self.score == 0 {
            return;
        }
        let pos = self.scores.iter().position(|&s| self.score > s).unwrap_or(self.scores.len());
        if pos < HIGH_SCORES_KEPT {
            self.scores.insert(pos, self.score);
            self.scores.truncate(HIGH_SCORES_KEPT);
            self.new_rank = Some(pos);
            save_scores(&self.scores_path, &self.scores);
        }
    }

    fn step_seconds(&self) -> f32 {
        (START_STEP_MS - STEP_SPEEDUP_MS * self.eaten as f32).max(MIN_STEP_MS) / 1000.0
    }

    fn place_food(&mut self) {
        let free = (COLS * ROWS) as usize - self.snake.len();
        if free == 0 {
            return;
        }
        let mut k = self.rng.range(free as i32);
        for y in 0..ROWS {
            for x in 0..COLS {
                if !self.snake.contains(&(x, y)) {
                    if k == 0 {
                        self.food = (x, y);
                        return;
                    }
                    k -= 1;
                }
            }
        }
    }

    fn start(&mut self) {
        self.demo = false;
        self.reset();
        self.set_state(State::Playing);
    }

    fn set_state(&mut self, s: State) {
        self.state = s;
        self.state_t = 0.0;
    }

    fn action(&mut self, a: Action) {
        match (self.state, a) {
            (State::Title, Action::Confirm) | (State::Over, Action::Confirm) | (State::Won, Action::Confirm) => self.start(),
            (State::Title, Action::ToggleWalls) | (State::Over, Action::ToggleWalls) => self.wrap = !self.wrap,
            (State::Playing, Action::Pause) => self.set_state(State::Paused),
            (State::Paused, Action::Pause) | (State::Paused, Action::Confirm) => self.set_state(State::Playing),
            (State::Playing, Action::Steer(d)) => self.queue_turn(d),
            (State::Paused, Action::Steer(d)) => {
                self.set_state(State::Playing);
                self.queue_turn(d);
            }
            _ => {}
        }
    }

    fn queue_turn(&mut self, d: Dir) {
        let last = *self.queued.back().unwrap_or(&self.dir);
        if d == last || d == last.opposite() || self.queued.len() >= INPUT_BUFFER {
            return;
        }
        self.queued.push_back(d);
    }

    fn update(&mut self, dt: f32) {
        self.state_t += dt;
        match self.state {
            State::Playing => {}
            State::Title => {
                // attract mode: the computer plays behind the title
                if self.demo {
                    self.acc += dt;
                    while self.acc >= 0.09 {
                        self.acc -= 0.09;
                        let d = self.autopilot();
                        self.dir = d;
                        if !self.tick() {
                            self.reset();
                        }
                    }
                }
                return;
            }
            State::Dying => {
                if self.state_t >= DEATH_PAUSE_S {
                    self.set_state(State::Over);
                }
                return;
            }
            _ => return,
        }
        self.acc += dt;
        while self.acc >= self.step_seconds() && self.state == State::Playing {
            self.acc -= self.step_seconds();
            if let Some(d) = self.queued.pop_front() {
                if d != self.dir.opposite() {
                    self.dir = d;
                }
            }
            if !self.tick() {
                self.set_state(State::Dying);
                self.record_score();
            } else if self.snake.len() as i32 == COLS * ROWS {
                self.set_state(State::Won);
                self.record_score();
            }
        }
    }

    fn next_cell(&self, d: Dir) -> Option<(i32, i32)> {
        let (hx, hy) = self.snake[0];
        let (dx, dy) = d.delta();
        let (mut nx, mut ny) = (hx + dx, hy + dy);
        if self.wrap {
            nx = nx.rem_euclid(COLS);
            ny = ny.rem_euclid(ROWS);
        } else if nx < 0 || ny < 0 || nx >= COLS || ny >= ROWS {
            return None;
        }
        Some((nx, ny))
    }

    fn hits_body(&self, c: (i32, i32)) -> bool {
        // the tail moves out of the way this step unless the snake is growing
        let n = if self.grow > 0 { self.snake.len() } else { self.snake.len() - 1 };
        self.snake.iter().take(n).any(|&s| s == c)
    }

    /// One move. Returns false if the snake crashed.
    fn tick(&mut self) -> bool {
        let Some(nh) = self.next_cell(self.dir) else { return false };
        if self.hits_body(nh) {
            return false;
        }
        self.snake.push_front(nh);
        if self.grow > 0 {
            self.grow -= 1;
        } else {
            self.snake.pop_back();
        }
        if nh == self.food {
            self.eaten += 1;
            self.grow += GROW_PER_FOOD;
            if !self.demo {
                self.score += FOOD_POINTS;
                if self.score > self.best {
                    self.best = self.score;
                    self.new_best = true;
                }
            }
            self.place_food();
        }
        true
    }

    fn autopilot(&self) -> Dir {
        let (fx, fy) = self.food;
        let mut best: Option<(i32, Dir)> = None;
        for d in [Dir::Up, Dir::Down, Dir::Left, Dir::Right] {
            if d == self.dir.opposite() {
                continue;
            }
            if let Some(c) = self.next_cell(d) {
                if self.hits_body(c) {
                    continue;
                }
                let mut cost = ((c.0 - fx).abs() + (c.1 - fy).abs()) * 4;
                // avoid stepping next to its own body where possible
                let crowd = [Dir::Up, Dir::Down, Dir::Left, Dir::Right]
                    .iter()
                    .filter(|dd| {
                        let (ddx, ddy) = dd.delta();
                        self.snake.contains(&(c.0 + ddx, c.1 + ddy))
                    })
                    .count() as i32;
                cost += crowd;
                if best.map_or(true, |(b, _)| cost < b) {
                    best = Some((cost, d));
                }
            }
        }
        best.map(|(_, d)| d).unwrap_or(self.dir)
    }

    // ---------- Drawing ----------

    fn cell_rect(x: i32, y: i32) -> (f32, f32) {
        (MARGIN + x as f32 * CELL, HUD_H + y as f32 * CELL)
    }

    fn draw(&mut self) {
        clear_background(BG);
        self.hud_drawn.clear();
        self.draw_board();
        self.draw_food();
        self.draw_snake();
        self.draw_hud();
        self.draw_overlay();
    }

    fn draw_board(&self) {
        for y in 0..ROWS {
            for x in 0..COLS {
                let (px, py) = Self::cell_rect(x, y);
                let c = if (x + y) % 2 == 0 { BOARD_A } else { BOARD_B };
                draw_rectangle(px, py, CELL, CELL, c);
            }
        }
        let wall = if self.wrap { Color::new(WALL.r, WALL.g, WALL.b, 0.35) } else { WALL };
        draw_rectangle_lines(MARGIN - 3.0, HUD_H - 3.0, BOARD_W + 6.0, BOARD_H + 6.0, 3.0, wall);
    }

    fn draw_food(&self) {
        let (px, py) = Self::cell_rect(self.food.0, self.food.1);
        let pulse = 1.0 + 0.06 * (get_time() as f32 * 6.0).sin();
        let r = CELL * 0.36 * pulse;
        let (cx, cy) = (px + CELL / 2.0, py + CELL / 2.0 + 1.0);
        draw_circle(cx, cy, r, FOOD);
        draw_circle(cx - r * 0.35, cy - r * 0.35, r * 0.25, Color::new(1.0, 0.7, 0.65, 0.8));
        draw_line(cx, cy - r, cx + 2.0, cy - r - 5.0, 2.0, Color::new(0.4, 0.25, 0.1, 1.0));
        draw_circle(cx + 5.0, cy - r - 3.0, 3.0, LEAF);
    }

    fn draw_snake(&self) {
        let n = self.snake.len();
        let crashed = matches!(self.state, State::Dying | State::Over);
        let flash = self.state == State::Dying && ((self.state_t * 10.0) as i32) % 2 == 0;
        for (i, &(x, y)) in self.snake.iter().enumerate().rev() {
            let (px, py) = Self::cell_rect(x, y);
            let t = if n > 1 { i as f32 / (n - 1) as f32 } else { 0.0 };
            let mut col = if i == 0 {
                SNAKE_HEAD
            } else {
                Color::new(
                    SNAKE_BODY.r + (SNAKE_TAIL.r - SNAKE_BODY.r) * t,
                    SNAKE_BODY.g + (SNAKE_TAIL.g - SNAKE_BODY.g) * t,
                    SNAKE_BODY.b + (SNAKE_TAIL.b - SNAKE_BODY.b) * t,
                    1.0,
                )
            };
            if crashed {
                col = if flash { WHITE } else { Color::new(col.r * 0.6, col.g * 0.6, col.b * 0.6, 1.0) };
            }
            let inset = 2.0;
            draw_rectangle(px + inset, py + inset, CELL - inset * 2.0, CELL - inset * 2.0, col);
            // join segments so the body reads as one piece
            if i + 1 < n {
                let (nx, ny) = self.snake[i + 1];
                if (nx - x).abs() + (ny - y).abs() == 1 {
                    let (qx, qy) = Self::cell_rect(nx, ny);
                    let mx = (px + qx) / 2.0;
                    let my = (py + qy) / 2.0;
                    draw_rectangle(mx + inset, my + inset, CELL - inset * 2.0, CELL - inset * 2.0, col);
                }
            }
        }
        // eyes
        if let Some(&(x, y)) = self.snake.front() {
            let (px, py) = Self::cell_rect(x, y);
            let (cx, cy) = (px + CELL / 2.0, py + CELL / 2.0);
            let (dx, dy) = self.dir.delta();
            let (fx, fy) = (dx as f32, dy as f32);
            let (sx, sy) = (-fy, fx);
            for s in [-1.0, 1.0] {
                let ex = cx + fx * 5.0 + sx * 6.0 * s;
                let ey = cy + fy * 5.0 + sy * 6.0 * s;
                draw_circle(ex, ey, 3.5, WHITE);
                let pupil = if crashed { DARKGRAY } else { BLACK };
                draw_circle(ex + fx * 1.2, ey + fy * 1.2, 1.8, pupil);
            }
        }
    }

    fn draw_hud(&mut self) {
        let y = 38.0;
        draw_text(&format!("SCORE {}", self.score), MARGIN, y, 32.0, TEXT);
        self.hud_drawn.push("score");
        let best = format!("BEST {}", self.best);
        let bw = measure_text(&best, None, 32, 1.0).width;
        draw_text(&best, WIN_W - MARGIN - bw, y, 32.0, GOLD);
        self.hud_drawn.push("best");
        let len = format!("LENGTH {}", self.snake.len());
        let lw = measure_text(&len, None, 22, 1.0).width;
        draw_text(&len, WIN_W / 2.0 - lw / 2.0, y - 4.0, 22.0, DIM);
        self.hud_drawn.push("length");
        let mode = if self.wrap { "WRAP" } else { "WALLS" };
        let mw = measure_text(mode, None, 16, 1.0).width;
        draw_text(mode, WIN_W / 2.0 - mw / 2.0, y + 12.0, 16.0, DIM);
        self.hud_drawn.push("mode");
    }

    fn panel(&self, h: f32) -> (f32, f32, f32) {
        let w = 540.0;
        let x = WIN_W / 2.0 - w / 2.0;
        // the title panel sits high so the demo snake stays visible below it
        let y = if self.state == State::Title { HUD_H + 36.0 } else { HUD_H + BOARD_H / 2.0 - h / 2.0 };
        if self.state != State::Title {
            draw_rectangle(MARGIN, HUD_H, BOARD_W, BOARD_H, Color::new(0.0, 0.0, 0.0, 0.35));
        }
        draw_rectangle(x, y, w, h, Color::new(0.05, 0.08, 0.06, 0.82));
        draw_rectangle_lines(x, y, w, h, 2.0, SNAKE_BODY);
        (x, y, w)
    }

    fn centered(&self, s: &str, y: f32, size: f32, c: Color) {
        let w = measure_text(s, None, size as u16, 1.0).width;
        draw_text(s, WIN_W / 2.0 - w / 2.0, y, size, c);
    }

    /// The saved top-5 list: a heading and five numbered rows.
    fn draw_score_list(&self, top: f32, highlight: Option<usize>) {
        self.centered("TOP 5", top + 18.0, 22.0, GOLD);
        let x_rank = WIN_W / 2.0 - 70.0;
        let x_score = WIN_W / 2.0 + 70.0;
        for i in 0..HIGH_SCORES_KEPT {
            let row_y = top + 42.0 + i as f32 * 22.0;
            let mine = highlight == Some(i);
            let col = if mine { GOLD } else if i < self.scores.len() { TEXT } else { DIM };
            draw_text(&format!("{}.", i + 1), x_rank, row_y, 22.0, col);
            let s = self.scores.get(i).map(|s| s.to_string()).unwrap_or_else(|| "---".into());
            let sw = measure_text(&s, None, 22, 1.0).width;
            draw_text(&s, x_score - sw, row_y, 22.0, col);
            if mine {
                draw_text("<", x_score + 10.0, row_y, 22.0, GOLD);
            }
        }
    }

    fn draw_overlay(&self) {
        let blink = (get_time() * 1.25).fract() < 0.7;
        match self.state {
            State::Title => {
                let (_, y, _) = self.panel(368.0);
                self.centered("SNAKE", y + 64.0, 72.0, SNAKE_HEAD);
                self.centered("Arrow keys or WASD to steer", y + 104.0, 22.0, TEXT);
                let rule = if self.wrap { "Eat the apples, don't hit yourself" } else { "Eat the apples, don't hit the walls or yourself" };
                self.centered(rule, y + 130.0, 22.0, TEXT);
                let walls = if self.wrap { "Edges: WRAP AROUND  (Tab to change)" } else { "Edges: SOLID WALLS  (Tab to change)" };
                self.centered(walls, y + 160.0, 20.0, DIM);
                self.draw_score_list(y + 176.0, None);
                if blink {
                    self.centered("Press SPACE or ENTER to start", y + 345.0, 26.0, GOLD);
                }
            }
            State::Paused => {
                let (_, y, _) = self.panel(130.0);
                self.centered("PAUSED", y + 60.0, 52.0, TEXT);
                self.centered("P / Esc to resume", y + 100.0, 22.0, DIM);
            }
            State::Over | State::Won => {
                let (_, y, _) = self.panel(368.0);
                let title = if self.state == State::Won { "YOU WIN!" } else { "GAME OVER" };
                self.centered(title, y + 64.0, 56.0, if self.state == State::Won { GOLD } else { FOOD });
                self.centered(&format!("Score {}   Length {}", self.score, self.snake.len()), y + 108.0, 28.0, TEXT);
                if self.new_best {
                    self.centered("New best!", y + 140.0, 24.0, GOLD);
                } else if self.new_rank.is_some() {
                    self.centered("You made the top 5!", y + 140.0, 24.0, GOLD);
                } else {
                    self.centered(&format!("Best {}", self.best), y + 140.0, 24.0, DIM);
                }
                self.draw_score_list(y + 172.0, self.new_rank);
                if blink {
                    self.centered("Press SPACE or ENTER to play again", y + 350.0, 24.0, GOLD);
                }
            }
            _ => {}
        }
    }
}

fn read_input(g: &mut Game) {
    let map = [
        (KeyCode::Up, Action::Steer(Dir::Up)),
        (KeyCode::W, Action::Steer(Dir::Up)),
        (KeyCode::Down, Action::Steer(Dir::Down)),
        (KeyCode::S, Action::Steer(Dir::Down)),
        (KeyCode::Left, Action::Steer(Dir::Left)),
        (KeyCode::A, Action::Steer(Dir::Left)),
        (KeyCode::Right, Action::Steer(Dir::Right)),
        (KeyCode::D, Action::Steer(Dir::Right)),
        (KeyCode::Space, Action::Confirm),
        (KeyCode::Enter, Action::Confirm),
        (KeyCode::KpEnter, Action::Confirm),
        (KeyCode::P, Action::Pause),
        (KeyCode::Escape, Action::Pause),
        (KeyCode::Tab, Action::ToggleWalls),
    ];
    for (k, a) in map {
        if is_key_pressed(k) {
            g.action(a);
        }
    }
}

fn window_conf() -> Conf {
    Conf {
        window_title: "Snake".to_owned(),
        window_width: WIN_W as i32,
        window_height: WIN_H as i32,
        window_resizable: false,
        high_dpi: false,
        ..Default::default()
    }
}

fn save_screenshot(path: &str) {
    let img = get_screen_data();
    let mut flipped = img;
    for px in flipped.bytes.chunks_mut(4) {
        px[3] = 255;
    }
    if let Some(dir) = std::path::Path::new(path).parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    flipped.export_png(path);
}

struct Step {
    step: &'static str,
    passed: bool,
    detail: String,
}

fn json_escape(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}

fn write_self_test(path: &str, steps: &[Step]) {
    let items: Vec<String> = steps
        .iter()
        .map(|s| format!("    {{\"step\": \"{}\", \"passed\": {}, \"detail\": \"{}\"}}", s.step, s.passed, json_escape(&s.detail)))
        .collect();
    let out = format!("{{\n  \"version\": 1,\n  \"steps\": [\n{}\n  ]\n}}\n", items.join(",\n"));
    if let Some(dir) = std::path::Path::new(path).parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    std::fs::write(path, out).expect("write self-test file");
}

/// Plays a scripted game the way a player would and measures it from the game's own state.
async fn self_test(path: &str) {
    let mut g = Game::new(0x5eed_1234);
    // the test uses its own score file next to its report, never the player's real list
    let score_file = std::path::Path::new(path).with_file_name("selftest-highscores.txt");
    if let Some(dir) = score_file.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let _ = std::fs::write(&score_file, "50\n30\n20\n5\n");
    g.use_score_file(Some(score_file.clone()));
    let mut steps = Vec::new();
    let dt = 1.0 / 60.0;
    let run = |g: &mut Game, secs: f32| {
        let frames = (secs / dt) as i32;
        for _ in 0..frames {
            g.update(dt);
        }
    };

    // Title screen → press Space like a player.
    g.action(Action::Confirm);
    let started = g.state == State::Playing;
    // keep food out of the way while measuring movement
    g.food = (0, 0);
    let h0 = g.snake[0];
    run(&mut g, 0.8);
    let h1 = g.snake[0];
    g.action(Action::Steer(Dir::Up));
    run(&mut g, 0.5);
    let h2 = g.snake[0];
    let moved_right = h1.0 - h0.0;
    let moved_up = h1.1 - h2.1;
    steps.push(Step {
        step: "move",
        passed: started && moved_right >= 3 && moved_up >= 1 && g.dir == Dir::Up && g.state == State::Playing,
        detail: format!("started={started}; moved {moved_right} cells right in 0.8 s, then turned up and moved {moved_up} cells in 0.5 s"),
    });

    // Eat: put an apple right ahead of the head and keep going.
    let (len0, score0) = (g.snake.len(), g.score);
    let (dx, dy) = g.dir.delta();
    g.food = (g.snake[0].0 + dx, g.snake[0].1 + dy);
    let step_before = g.step_seconds();
    run(&mut g, 0.5);
    let ate = g.eaten >= 1;
    let grew = g.snake.len() as i32 - len0 as i32;
    let scored = g.score - score0;
    let new_food_free = !g.snake.contains(&g.food);
    steps.push(Step {
        step: "act",
        passed: ate && grew == GROW_PER_FOOD as i32 && scored == FOOD_POINTS && new_food_free && g.step_seconds() < step_before,
        detail: format!(
            "ate {} apple(s): length {} -> {}, score +{}, new apple on a free cell: {}, move time {:.0} ms -> {:.0} ms",
            g.eaten,
            len0,
            g.snake.len(),
            scored,
            new_food_free,
            step_before * 1000.0,
            g.step_seconds() * 1000.0
        ),
    });

    // Crash into the top wall → game over, then restart.
    g.food = (COLS - 1, ROWS - 1);
    run(&mut g, 4.0);
    let crashed = g.state == State::Over;
    let best_kept = g.best == 50;
    let saved = load_scores(&Some(score_file.clone()));
    let list_ok = saved == vec![50, 30, 20, 10, 5] && g.new_rank == Some(3);
    g.action(Action::Confirm);
    let restarted = g.state == State::Playing && g.score == 0 && g.snake.len() == START_LEN;
    steps.push(Step {
        step: "rules",
        passed: crashed && best_kept && list_ok && restarted,
        detail: format!(
            "hit the wall -> game over: {crashed}; best score kept: {best_kept}; top-5 file after scoring 10 on [50,30,20,5]: {saved:?} (4th place: {list_ok}); restart resets score and length: {restarted}"
        ),
    });

    // HUD: draw real frames and check what the HUD put on screen.
    let mut img = get_screen_data();
    for i in 0..5 {
        g.draw();
        if i == 4 {
            img = get_screen_data();
        }
        next_frame().await;
    }
    let need = ["score", "best", "length", "mode"];
    let missing: Vec<_> = need.iter().filter(|n| !g.hud_drawn.contains(n)).collect();
    let lit = img.bytes.chunks(4).filter(|p| p[0] as u32 + p[1] as u32 + p[2] as u32 > 120).count();
    steps.push(Step {
        step: "hud",
        passed: missing.is_empty() && lit > 0,
        detail: format!("drawn: score, best, length and edge mode above the board; missing: {:?}; {} bright pixels on screen", missing, lit),
    });

    write_self_test(path, &steps);
}

/// The check modes (--screenshot / --self-test) may run on a machine with no screen attached.
/// On Linux, when there's no display, rerun this program inside a hidden virtual screen (Xvfb).
/// Normal play is unchanged.
#[cfg(target_os = "linux")]
fn headless_fallback() -> Option<i32> {
    use std::path::Path;
    use std::process::{Command, Stdio};
    let args: Vec<String> = std::env::args().collect();
    let check_mode = args.iter().any(|a| a == "--screenshot" || a == "--self-test");
    let set = |k: &str| std::env::var_os(k).map_or(false, |d| !d.is_empty());
    if !check_mode || set("DISPLAY") || set("WAYLAND_DISPLAY") || set("SNAKE_IN_XVFB") {
        return None;
    }
    let exe = std::env::current_exe().ok()?;
    if let Ok(st) = Command::new("xvfb-run")
        .args(["-a", "-s", "-screen 0 1024x768x24"])
        .arg(&exe)
        .args(&args[1..])
        .env("SNAKE_IN_XVFB", "1")
        .status()
    {
        return Some(st.code().unwrap_or(1));
    }
    // no xvfb-run: start Xvfb ourselves on a free display number
    for n in 90..120 {
        let sock = format!("/tmp/.X11-unix/X{n}");
        if Path::new(&sock).exists() {
            continue;
        }
        let mut xvfb = Command::new("Xvfb")
            .args([format!(":{n}"), "-screen".into(), "0".into(), "1024x768x24".into(), "-nolisten".into(), "tcp".into()])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .ok()?;
        for _ in 0..50 {
            if Path::new(&sock).exists() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(100));
        }
        let st = Command::new(&exe)
            .args(&args[1..])
            .env("DISPLAY", format!(":{n}"))
            .env("SNAKE_IN_XVFB", "1")
            .status();
        let _ = xvfb.kill();
        let _ = xvfb.wait();
        return Some(st.ok().and_then(|s| s.code()).unwrap_or(1));
    }
    None
}

#[cfg(not(target_os = "linux"))]
fn headless_fallback() -> Option<i32> {
    None
}

fn main() {
    if let Some(code) = headless_fallback() {
        std::process::exit(code);
    }
    macroquad::Window::from_config(window_conf(), run());
}

async fn run() {
    let args: Vec<String> = std::env::args().collect();
    let arg_after = |flag: &str| args.iter().position(|a| a == flag).and_then(|i| args.get(i + 1)).cloned();
    let shot = arg_after("--screenshot");
    let test = arg_after("--self-test");

    if let Some(path) = test {
        self_test(&path).await;
        return;
    }

    let seed = if shot.is_some() {
        87109
    } else {
        (macroquad::miniquad::date::now() * 1000.0) as u64 ^ 0x9e37_79b9_7f4a_7c15
    };
    let mut g = Game::new(seed);
    if shot.is_none() {
        g.use_score_file(high_score_file());
    }
    let mut frames = 0u32;

    loop {
        if shot.is_none() {
            read_input(&mut g);
        }
        let dt = if shot.is_some() { 1.0 / 60.0 } else { get_frame_time().min(0.1) };
        g.update(dt);
        g.draw();
        frames += 1;
        if let Some(path) = &shot {
            if frames >= 120 {
                save_screenshot(path);
                return;
            }
        }
        next_frame().await;
    }
}

