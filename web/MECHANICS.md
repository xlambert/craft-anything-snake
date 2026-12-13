# Snake 3D — mechanics sheet

Clean room: nothing inside the original program was read and no pictures of it
were available, so every number below that isn't in the person's request is
**estimated** (a common value for this kind of game). Deep mode or a screenshot
of the original would settle them.

## Board
| Value | Number | Source |
|---|---|---|
| Board size | 20 × 20 cells | estimated |
| Camera | perspective, 40° field of view, tilted 58° above the board, fixed | request ("tilted camera"); angles estimated |

## Snake
| Value | Number | Source |
|---|---|---|
| Starting length | 3 cells | estimated |
| Starting position / heading | left of centre, heading right | estimated |
| Starting step time | 150 ms per cell (≈6.7 cells/s) | estimated |
| Speed-up per apple | 4 ms faster per apple | request says apples speed it up; amount estimated |
| Fastest step | 60 ms per cell | estimated |
| Turn buffer | up to 2 queued turns; reversing is ignored | estimated |
| Growth | +1 cell per apple | estimated (classic rule) |

## Scoring and rules
| Value | Number | Source |
|---|---|---|
| Apple score | 10 points | request |
| Walls end the game | in solid-walls mode | request |
| Hitting yourself ends the game | always | request |
| Edge mode | solid walls (default) or wrap-around, Tab switches, remembered in the browser | request; default estimated |
| High scores | top 5, saved in the browser (score, edge mode, date) | request; stored fields estimated |

## Controls
| Key | Action | Source |
|---|---|---|
| Arrow keys / W A S D | steer | request |
| P or Esc | pause / resume | request |
| Tab | switch solid walls ↔ wrap-around (any time) | request; "any time" estimated |
| Enter or Space | start from the title screen, play again after game over | estimated |
| Esc on game over, Q while paused | back to the title screen | estimated |

## Title screen
Demo snake plays by itself (steps every 110 ms, heads for the apple and avoids
trapping itself; restarts 0.9 s after it dies). Shows the top-5 list and the
current edge mode. Source: request; demo speed estimated.

## On screen while playing
Score top-left, best score top-right, edge mode and snake length top-centre.
Source: estimated (no pictures of the original).
