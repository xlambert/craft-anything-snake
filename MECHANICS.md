# Snake — mechanics sheet

There is no original to measure (the request was "a snake game in Rust"), so every value below is
**estimated** from the classic grid snake genre. Values live as constants at the top of `src/main.rs`.

## Board
| Value | Setting | Source |
|---|---|---|
| Board size | 24 × 20 cells | estimated |
| Cell size | 28 px | estimated |
| Edges | Solid walls (crash) by default; wrap-around selectable with Tab on the title / game-over screen | estimated (open question to the person) |

## Movement
| Value | Setting | Source |
|---|---|---|
| Starting length | 3 cells, centre-left, heading right | estimated |
| Time between moves at start | 200 ms (5 cells/s) | person asked to start slower (was 140 ms); exact value estimated |
| Speed-up per apple | 7 ms quicker per apple (fastest reached after 20 apples) | person asked to speed up faster (was 3 ms); exact value estimated |
| Fastest move time | 60 ms (~16.7 cells/s) | estimated |
| Reversing | Not allowed (turning straight back is ignored) | estimated |
| Turn buffer | Up to 2 turns remembered between moves | estimated |

## Eating and scoring
| Value | Setting | Source |
|---|---|---|
| Points per apple | 10 | estimated |
| Growth per apple | +1 cell | estimated |
| Apple placement | Random free cell, one apple at a time | estimated |
| Best score | Top of the saved list | person request |
| High-score list | Top 5 scores, saved to a file and kept between runs (per-user data folder: `~/.local/share/snake-game/highscores.txt` on Linux, `%APPDATA%\snake-game` on Windows, `~/Library/Application Support/snake-game` on macOS) | person request |
| Win | Filling the whole board | estimated |

## Death
| Value | Setting | Source |
|---|---|---|
| Crash into wall (solid mode) | Game over | estimated |
| Crash into own body | Game over (moving into the cell the tail is leaving is allowed) | estimated |
| Crash flash before game-over panel | 0.6 s | estimated |

## Controls
| Action | Keys |
|---|---|
| Steer | Arrow keys or W A S D |
| Start / play again | Space or Enter |
| Pause / resume | P or Esc (a steering key also resumes) |
| Switch edges: walls / wrap | Tab (title and game-over screens) |

## On-screen information
Top bar: score (left), length and edge mode (centre), best score (right, gold).
Panels: title (controls, "don't hit the walls or yourself", edge mode, top-5 list), paused,
game over (score, length, "New best!" / "You made the top 5!" / best, top-5 list with your new entry marked).

## Computer player
Only on the title screen (attract mode): moves every 90 ms, steers greedily toward the apple,
avoids immediate crashes and prefers cells away from its own body. Its apples don't score.
