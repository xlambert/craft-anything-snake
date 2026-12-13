import * as THREE from './three.module.min.js';

// ---------------------------------------------------------------------------
// Numbers that shape play (see MECHANICS.md / mechanics.json)
// ---------------------------------------------------------------------------
const CFG = {
  cols: 20,
  rows: 20,
  startLength: 3,
  startInterval: 150,   // ms per step at the start
  speedStep: 4,         // ms faster per apple
  minInterval: 60,      // fastest step
  appleScore: 10,
  demoInterval: 110,    // title-screen demo snake step
  maxScores: 5,
  queueSize: 2,         // buffered turns
};

const params = new URLSearchParams(location.search);
const SELFTEST = params.has('selftest') || params.has('self-test');
const STORE_KEY = SELFTEST ? 'snake3d.selftest.scores' : 'snake3d.highscores';
const MODE_KEY = SELFTEST ? 'snake3d.selftest.mode' : 'snake3d.mode';

const DIRS = {
  up: { x: 0, y: -1 },
  down: { x: 0, y: 1 },
  left: { x: -1, y: 0 },
  right: { x: 1, y: 0 },
};

// ---------------------------------------------------------------------------
// Simulation
// ---------------------------------------------------------------------------
class Snake {
  constructor(cols, rows, wrap) {
    this.cols = cols;
    this.rows = rows;
    this.wrap = wrap;
    this.reset();
  }

  reset() {
    const cy = Math.floor(this.rows / 2);
    const cx = Math.floor(this.cols / 2) - 2;
    this.body = [];
    for (let i = 0; i < CFG.startLength; i++) this.body.push({ x: cx - i, y: cy });
    this.prev = this.body.map((p) => ({ ...p }));
    this.dir = { ...DIRS.right };
    this.queue = [];
    this.alive = true;
    this.score = 0;
    this.eaten = 0;
    this.interval = CFG.startInterval;
    this.steps = 0;
    this.deathCause = null;
    this.placeApple();
  }

  get head() { return this.body[0]; }

  turn(d) {
    const last = this.queue.length ? this.queue[this.queue.length - 1] : this.dir;
    if (d.x === -last.x && d.y === -last.y) return false; // no reversing
    if (d.x === last.x && d.y === last.y) return false;
    if (this.queue.length >= CFG.queueSize) return false;
    this.queue.push({ ...d });
    return true;
  }

  placeApple() {
    const free = [];
    const taken = new Set(this.body.map((p) => p.x + ',' + p.y));
    for (let y = 0; y < this.rows; y++)
      for (let x = 0; x < this.cols; x++)
        if (!taken.has(x + ',' + y)) free.push({ x, y });
    this.apple = free.length ? free[Math.floor(Math.random() * free.length)] : null;
  }

  nextCell(d) {
    const h = this.head;
    let x = h.x + d.x, y = h.y + d.y;
    if (this.wrap) {
      x = (x + this.cols) % this.cols;
      y = (y + this.rows) % this.rows;
    }
    return { x, y };
  }

  // returns null | 'ate' | 'wall' | 'self'
  step() {
    if (!this.alive) return null;
    if (this.queue.length) this.dir = this.queue.shift();
    const n = this.nextCell(this.dir);
    const old = this.body.map((p) => ({ ...p }));
    if (n.x < 0 || n.y < 0 || n.x >= this.cols || n.y >= this.rows) {
      this.alive = false;
      this.deathCause = 'wall';
      this.prev = old;
      return 'wall';
    }
    const ate = this.apple && n.x === this.apple.x && n.y === this.apple.y;
    const checkLen = ate ? this.body.length : this.body.length - 1; // tail moves away unless growing
    for (let i = 0; i < checkLen; i++) {
      if (this.body[i].x === n.x && this.body[i].y === n.y) {
        this.alive = false;
        this.deathCause = 'self';
        this.prev = old;
        return 'self';
      }
    }
    this.body.unshift(n);
    if (!ate) this.body.pop();
    this.prev = this.body.map((p, i) => (old[i] ? old[i] : { ...p }));
    this.steps++;
    if (ate) {
      this.score += CFG.appleScore;
      this.eaten++;
      this.interval = Math.max(CFG.minInterval, CFG.startInterval - CFG.speedStep * this.eaten);
      this.placeApple();
      return 'ate';
    }
    return null;
  }
}

// Title-screen demo: heads for the apple but avoids boxing itself in.
function demoChoose(sim) {
  const options = [];
  const occupied = new Set();
  for (let i = 0; i < sim.body.length - 1; i++) occupied.add(sim.body[i].x + ',' + sim.body[i].y);
  for (const d of Object.values(DIRS)) {
    if (d.x === -sim.dir.x && d.y === -sim.dir.y) continue;
    const n = sim.nextCell(d);
    if (n.x < 0 || n.y < 0 || n.x >= sim.cols || n.y >= sim.rows) continue;
    if (occupied.has(n.x + ',' + n.y)) continue;
    const area = flood(sim, n, occupied);
    let dx = Math.abs(n.x - sim.apple.x), dy = Math.abs(n.y - sim.apple.y);
    if (sim.wrap) { dx = Math.min(dx, sim.cols - dx); dy = Math.min(dy, sim.rows - dy); }
    options.push({ d, area, dist: dx + dy + Math.random() * 0.6 });
  }
  if (!options.length) return;
  const roomy = options.filter((o) => o.area >= sim.body.length + 2);
  let pick;
  if (roomy.length) pick = roomy.sort((a, b) => a.dist - b.dist)[0];
  else pick = options.sort((a, b) => b.area - a.area)[0];
  if (pick.d.x !== sim.dir.x || pick.d.y !== sim.dir.y) sim.turn(pick.d);
}

function flood(sim, start, occupied) {
  const seen = new Set([start.x + ',' + start.y]);
  const stack = [start];
  let count = 0;
  while (stack.length && count < 200) {
    const c = stack.pop();
    count++;
    for (const d of Object.values(DIRS)) {
      let x = c.x + d.x, y = c.y + d.y;
      if (sim.wrap) { x = (x + sim.cols) % sim.cols; y = (y + sim.rows) % sim.rows; }
      else if (x < 0 || y < 0 || x >= sim.cols || y >= sim.rows) continue;
      const k = x + ',' + y;
      if (seen.has(k) || occupied.has(k)) continue;
      seen.add(k);
      stack.push({ x, y });
    }
  }
  return count;
}

// ---------------------------------------------------------------------------
// High scores (top 5, saved in the browser)
// ---------------------------------------------------------------------------
function loadScores() {
  try {
    const s = JSON.parse(localStorage.getItem(STORE_KEY) || '[]');
    return Array.isArray(s) ? s.slice(0, CFG.maxScores) : [];
  } catch { return []; }
}
function saveScores(list) {
  try { localStorage.setItem(STORE_KEY, JSON.stringify(list)); } catch { /* storage off */ }
}
function submitScore(score, wrap) {
  const list = loadScores();
  if (score <= 0) return { list, rank: -1 };
  const entry = { score, mode: wrap ? 'wrap' : 'walls', date: new Date().toISOString().slice(0, 10), id: Date.now() };
  list.push(entry);
  list.sort((a, b) => b.score - a.score || a.id - b.id);
  const top = list.slice(0, CFG.maxScores);
  saveScores(top);
  return { list: top, rank: top.indexOf(entry) };
}
function renderScores(el, list, freshRank = -1) {
  el.innerHTML = '';
  for (let i = 0; i < CFG.maxScores; i++) {
    const li = document.createElement('li');
    const e = list[i];
    if (e) {
      li.innerHTML = `<span class="rank">${i + 1}.</span><span class="pts">${e.score}</span><span class="m">${e.mode === 'wrap' ? 'wrap' : 'walls'} · ${e.date}</span>`;
      if (i === freshRank) li.classList.add('fresh');
    } else {
      li.className = 'empty';
      li.innerHTML = `<span class="rank">${i + 1}.</span><span class="pts">---</span><span class="m"></span>`;
    }
    el.appendChild(li);
  }
}

// ---------------------------------------------------------------------------
// 3D scene
// ---------------------------------------------------------------------------
const stage = document.getElementById('stage');
const renderer = new THREE.WebGLRenderer({ antialias: true, preserveDrawingBuffer: true });
renderer.setPixelRatio(Math.min(window.devicePixelRatio || 1, 2));
renderer.shadowMap.enabled = true;
renderer.shadowMap.type = THREE.PCFSoftShadowMap;
stage.appendChild(renderer.domElement);

const scene = new THREE.Scene();
scene.background = new THREE.Color(0x0b1016);
scene.fog = new THREE.Fog(0x0b1016, 40, 75);

const camera = new THREE.PerspectiveCamera(40, 1, 0.1, 200);
const CAM_TILT = THREE.MathUtils.degToRad(58); // camera elevation above the board

scene.add(new THREE.HemisphereLight(0xcfe8ff, 0x1a2418, 1.25));
const sun = new THREE.DirectionalLight(0xffffff, 1.6);
sun.position.set(-8, 20, 10);
sun.castShadow = true;
sun.shadow.mapSize.set(2048, 2048);
const sc = sun.shadow.camera;
sc.left = -14; sc.right = 14; sc.top = 14; sc.bottom = -14; sc.near = 1; sc.far = 60;
sun.shadow.bias = -0.0005;
scene.add(sun);

const W = CFG.cols, H = CFG.rows;
const toWorld = (x, y) => [x - W / 2 + 0.5, y - H / 2 + 0.5];

// board with a soft checker pattern
function boardTexture() {
  const c = document.createElement('canvas');
  const s = 32;
  c.width = W * s; c.height = H * s;
  const g = c.getContext('2d');
  for (let y = 0; y < H; y++)
    for (let x = 0; x < W; x++) {
      g.fillStyle = (x + y) % 2 ? '#22402c' : '#2a4a34';
      g.fillRect(x * s, y * s, s, s);
    }
  const t = new THREE.CanvasTexture(c);
  t.colorSpace = THREE.SRGBColorSpace;
  t.magFilter = THREE.NearestFilter;
  t.anisotropy = 8;
  return t;
}
const board = new THREE.Mesh(
  new THREE.BoxGeometry(W, 0.4, H),
  [null, null, new THREE.MeshStandardMaterial({ map: boardTexture(), roughness: 0.9 }), null, null, null].map(
    (m) => m || new THREE.MeshStandardMaterial({ color: 0x142219, roughness: 0.9 })
  )
);
board.position.y = -0.2;
board.receiveShadow = true;
scene.add(board);

// base slab under everything
const base = new THREE.Mesh(
  new THREE.BoxGeometry(W + 3, 0.8, H + 3),
  new THREE.MeshStandardMaterial({ color: 0x10171d, roughness: 1 })
);
base.position.y = -0.8;
base.receiveShadow = true;
scene.add(base);

// solid walls
const wallMat = new THREE.MeshStandardMaterial({ color: 0x5b6b78, roughness: 0.7 });
const walls = new THREE.Group();
for (const [w, d, x, z] of [
  [W + 2, 1, 0, -H / 2 - 0.5],
  [W + 2, 1, 0, H / 2 + 0.5],
  [1, H, -W / 2 - 0.5, 0],
  [1, H, W / 2 + 0.5, 0],
]) {
  const m = new THREE.Mesh(new THREE.BoxGeometry(w, 0.7, d), wallMat);
  m.position.set(x, 0.15, z);
  m.castShadow = true;
  m.receiveShadow = true;
  walls.add(m);
}
scene.add(walls);

// wrap-around edges: a glowing dashed rim instead of walls
const rim = new THREE.Group();
const rimMat = new THREE.MeshBasicMaterial({ color: 0x55b4ff, transparent: true, opacity: 0.75 });
for (let i = 0; i < W; i++) {
  for (const z of [-H / 2 - 0.25, H / 2 + 0.25]) {
    const m = new THREE.Mesh(new THREE.BoxGeometry(0.6, 0.08, 0.12), rimMat);
    m.position.set(i - W / 2 + 0.5, 0.02, z);
    rim.add(m);
  }
}
for (let i = 0; i < H; i++) {
  for (const x of [-W / 2 - 0.25, W / 2 + 0.25]) {
    const m = new THREE.Mesh(new THREE.BoxGeometry(0.12, 0.08, 0.6), rimMat);
    m.position.set(x, 0.02, i - H / 2 + 0.5);
    rim.add(m);
  }
}
scene.add(rim);

// snake body (instanced)
const MAX_SEG = W * H;
const segGeo = new THREE.BoxGeometry(0.84, 0.66, 0.84);
const segMat = new THREE.MeshStandardMaterial({ color: 0xffffff, roughness: 0.45 });
const segs = new THREE.InstancedMesh(segGeo, segMat, MAX_SEG);
segs.castShadow = true;
segs.receiveShadow = true;
segs.count = 0;
segs.frustumCulled = false;
scene.add(segs);

// head
const head = new THREE.Group();
const headMat = new THREE.MeshStandardMaterial({ color: 0x7cf08a, roughness: 0.4 });
const headBox = new THREE.Mesh(new THREE.BoxGeometry(0.94, 0.78, 0.94), headMat);
headBox.castShadow = true;
head.add(headBox);
const eyeWhite = new THREE.MeshStandardMaterial({ color: 0xffffff, roughness: 0.3 });
const eyeBlack = new THREE.MeshStandardMaterial({ color: 0x111111, roughness: 0.2 });
for (const s of [-1, 1]) {
  const e = new THREE.Mesh(new THREE.SphereGeometry(0.14, 16, 12), eyeWhite);
  e.position.set(0.3, 0.3, s * 0.22);
  const p = new THREE.Mesh(new THREE.SphereGeometry(0.07, 12, 8), eyeBlack);
  p.position.set(0.41, 0.32, s * 0.22);
  head.add(e, p);
}
const tongue = new THREE.Mesh(new THREE.BoxGeometry(0.22, 0.04, 0.08), new THREE.MeshStandardMaterial({ color: 0xe0304a }));
tongue.position.set(0.55, -0.1, 0);
head.add(tongue);
scene.add(head);

// apple
const apple = new THREE.Group();
const appleBody = new THREE.Mesh(
  new THREE.SphereGeometry(0.36, 24, 18),
  new THREE.MeshStandardMaterial({ color: 0xe0303a, roughness: 0.35, emissive: 0x300000 })
);
appleBody.scale.y = 0.92;
appleBody.castShadow = true;
const stem = new THREE.Mesh(new THREE.CylinderGeometry(0.03, 0.04, 0.2, 6), new THREE.MeshStandardMaterial({ color: 0x5a3a1a }));
stem.position.y = 0.38;
const leaf = new THREE.Mesh(new THREE.SphereGeometry(0.1, 8, 6), new THREE.MeshStandardMaterial({ color: 0x4cc35a }));
leaf.scale.set(1.4, 0.35, 0.7);
leaf.position.set(0.11, 0.42, 0);
leaf.rotation.z = -0.4;
apple.add(appleBody, stem, leaf);
scene.add(apple);
const appleLight = new THREE.PointLight(0xff4040, 1.2, 3.5);
apple.add(appleLight);

// eat burst
const burst = [];
const burstGeo = new THREE.BoxGeometry(0.12, 0.12, 0.12);
const burstMat = new THREE.MeshBasicMaterial({ color: 0xff6a5a, transparent: true });
for (let i = 0; i < 14; i++) {
  const m = new THREE.Mesh(burstGeo, burstMat);
  m.visible = false;
  scene.add(m);
  burst.push({ m, v: new THREE.Vector3(), life: 0 });
}
function spawnBurst(x, y) {
  const [wx, wz] = toWorld(x, y);
  for (const b of burst) {
    b.m.position.set(wx, 0.3, wz);
    const a = Math.random() * Math.PI * 2;
    const sp = 2 + Math.random() * 2.5;
    b.v.set(Math.cos(a) * sp, 2 + Math.random() * 3, Math.sin(a) * sp);
    b.life = 0.5;
    b.m.visible = true;
  }
}

function fitCamera() {
  const w = window.innerWidth, h = window.innerHeight;
  renderer.setSize(w, h);
  camera.aspect = w / h;
  const vfov = THREE.MathUtils.degToRad(camera.fov);
  const hfov = 2 * Math.atan(Math.tan(vfov / 2) * camera.aspect);
  const needW = ((W + 3) / 2) / Math.tan(hfov / 2);
  const needH = ((H + 3) / 2) * 1.12 / Math.tan(vfov / 2);
  const d = Math.max(needW, needH) * 1.05;
  camera.position.set(0, Math.sin(CAM_TILT) * d, Math.cos(CAM_TILT) * d + 0.6);
  camera.lookAt(0, 0, 0.6);
  camera.updateProjectionMatrix();
}
window.addEventListener('resize', fitCamera);
fitCamera();
const camBase = camera.position.clone();

// ---------------------------------------------------------------------------
// Game state
// ---------------------------------------------------------------------------
const ui = {
  hud: document.getElementById('hud'),
  score: document.getElementById('hud-score'),
  best: document.getElementById('hud-best'),
  mode: document.getElementById('hud-mode'),
  length: document.getElementById('hud-length'),
  title: document.getElementById('title'),
  titleMode: document.getElementById('title-mode'),
  scoreList: document.getElementById('score-list'),
  paused: document.getElementById('paused'),
  over: document.getElementById('over'),
  overScore: document.getElementById('over-score'),
  overNew: document.getElementById('over-new'),
  overList: document.getElementById('over-list'),
};

let wrapMode = (() => { try { return localStorage.getItem(MODE_KEY) === 'wrap'; } catch { return false; } })();
let state = 'title'; // title | playing | paused | over
let player = new Snake(W, H, wrapMode);
let demo = new Snake(W, H, wrapMode);
let acc = 0;
let demoAcc = 0;
let demoDeadTimer = 0;
let shake = 0;
let headYaw = 0;
let elapsed = 0;

function activeSim() { return state === 'title' ? demo : player; }

function setMode(wrap) {
  wrapMode = wrap;
  player.wrap = wrap;
  demo.wrap = wrap;
  try { localStorage.setItem(MODE_KEY, wrap ? 'wrap' : 'walls'); } catch { /* ignore */ }
  walls.visible = !wrap;
  rim.visible = wrap;
  ui.mode.textContent = wrap ? 'Edges: wrap-around' : 'Walls: solid';
  ui.mode.classList.toggle('wrap', wrap);
  ui.titleMode.textContent = wrap ? 'Wrap-around' : 'Solid walls';
  ui.titleMode.classList.toggle('wrap', wrap);
}

function bestScore() {
  const l = loadScores();
  return Math.max(l.length ? l[0].score : 0, state === 'title' ? 0 : player.score);
}

function updateHud() {
  ui.score.textContent = String(player.score);
  ui.best.textContent = String(bestScore());
  ui.length.textContent = 'Length ' + player.body.length;
}

function show(s) {
  state = s;
  ui.title.classList.toggle('hidden', s !== 'title');
  ui.paused.classList.toggle('hidden', s !== 'paused');
  ui.over.classList.toggle('hidden', s !== 'over');
  ui.hud.classList.toggle('hidden', s === 'title');
  if (s === 'title') renderScores(ui.scoreList, loadScores());
  updateHud();
}

function startGame() {
  player = new Snake(W, H, wrapMode);
  acc = 0;
  headYaw = 0;
  show('playing');
}

function gameOver() {
  const { list, rank } = submitScore(player.score, wrapMode);
  ui.overScore.textContent = String(player.score);
  ui.overNew.classList.toggle('hidden', rank < 0);
  renderScores(ui.overList, list, rank);
  shake = 0.35;
  show('over');
}

function toTitle() {
  demo = new Snake(W, H, wrapMode);
  demoAcc = 0;
  show('title');
}

// ---------------------------------------------------------------------------
// Input
// ---------------------------------------------------------------------------
const KEYMAP = {
  ArrowUp: 'up', KeyW: 'up',
  ArrowDown: 'down', KeyS: 'down',
  ArrowLeft: 'left', KeyA: 'left',
  ArrowRight: 'right', KeyD: 'right',
};

function onKey(e) {
  const code = e.code || '';
  if (code === 'Tab') {
    e.preventDefault();
    setMode(!wrapMode);
    return;
  }
  if (KEYMAP[code]) {
    e.preventDefault();
    if (state === 'playing') player.turn(DIRS[KEYMAP[code]]);
    return;
  }
  if (code === 'Enter' || code === 'Space' || code === 'NumpadEnter') {
    e.preventDefault();
    if (state === 'title' || state === 'over') startGame();
    return;
  }
  if (code === 'KeyP' || code === 'Escape') {
    e.preventDefault();
    if (state === 'playing') show('paused');
    else if (state === 'paused') { acc = 0; show('playing'); }
    else if (state === 'over' && code === 'Escape') toTitle();
    return;
  }
  if (code === 'KeyQ' && state === 'paused') toTitle();
}
window.addEventListener('keydown', onKey);
window.addEventListener('blur', () => { if (state === 'playing' && !SELFTEST) show('paused'); });

// ---------------------------------------------------------------------------
// Loop
// ---------------------------------------------------------------------------
function update(dt) {
  elapsed += dt / 1000;
  if (state === 'playing') {
    acc += dt;
    while (acc >= player.interval) {
      acc -= player.interval;
      const r = player.step();
      if (r === 'ate') {
        spawnBurst(player.head.x, player.head.y);
        updateHud();
      } else if (r === 'wall' || r === 'self') {
        acc = 0;
        gameOver();
        break;
      }
    }
  } else if (state === 'title') {
    if (!demo.alive) {
      demoDeadTimer += dt;
      if (demoDeadTimer > 900) { demo = new Snake(W, H, wrapMode); demoDeadTimer = 0; demoAcc = 0; }
    } else {
      demoAcc += dt;
      while (demoAcc >= CFG.demoInterval) {
        demoAcc -= CFG.demoInterval;
        demoChoose(demo);
        const r = demo.step();
        if (r === 'ate') spawnBurst(demo.head.x, demo.head.y);
        if (demo.body.length > 60) { demo = new Snake(W, H, wrapMode); }
        if (!demo.alive) { demoAcc = 0; break; }
      }
    }
  }
  // burst particles
  const s = dt / 1000;
  for (const b of burst) {
    if (b.life <= 0) continue;
    b.life -= s;
    b.v.y -= 12 * s;
    b.m.position.addScaledVector(b.v, s);
    b.m.scale.setScalar(Math.max(0.01, b.life * 2));
    if (b.life <= 0) b.m.visible = false;
  }
  if (shake > 0) shake = Math.max(0, shake - s);
}

const tmpM = new THREE.Matrix4();
const tmpC = new THREE.Color();
const bodyA = new THREE.Color(0x4fd862);
const bodyB = new THREE.Color(0x1f8a3a);

function lerpPos(sim, i, alpha) {
  const c = sim.body[i];
  const p = sim.prev[i] || c;
  let px = p.x, py = p.y;
  // wrap-around: slide in from just outside the edge
  if (Math.abs(c.x - p.x) > 1) px = c.x + (c.x > p.x ? 1 : -1);
  if (Math.abs(c.y - p.y) > 1) py = c.y + (c.y > p.y ? 1 : -1);
  return [px + (c.x - px) * alpha, py + (c.y - py) * alpha];
}

function draw() {
  const sim = activeSim();
  const moving = (state === 'playing') || (state === 'title' && sim.alive);
  const alpha = moving ? Math.min(1, (state === 'title' ? demoAcc / CFG.demoInterval : acc / sim.interval)) : 1;
  // smooth slide between grid cells
  const n = sim.body.length;
  segs.count = Math.max(0, n - 1);
  for (let i = 1; i < n; i++) {
    const [gx, gy] = lerpPos(sim, i, alpha);
    const [wx, wz] = toWorld(gx, gy);
    const shrink = 1 - (i / n) * 0.18;
    tmpM.makeScale(shrink, shrink, shrink);
    tmpM.setPosition(wx, 0.33 * shrink, wz);
    segs.setMatrixAt(i - 1, tmpM);
    tmpC.copy(bodyA).lerp(bodyB, i / Math.max(1, n - 1));
    if (i % 2 === 0) tmpC.offsetHSL(0, 0, -0.03);
    segs.setColorAt(i - 1, tmpC);
  }
  segs.instanceMatrix.needsUpdate = true;
  if (segs.instanceColor) segs.instanceColor.needsUpdate = true;

  const [hx, hy] = lerpPos(sim, 0, alpha);
  const [hwx, hwz] = toWorld(hx, hy);
  head.position.set(hwx, 0.39, hwz);
  const targetYaw = Math.atan2(-sim.dir.y, sim.dir.x);
  let dy = targetYaw - headYaw;
  while (dy > Math.PI) dy -= Math.PI * 2;
  while (dy < -Math.PI) dy += Math.PI * 2;
  headYaw += dy * 0.35;
  head.rotation.y = headYaw;
  headMat.color.set(sim.alive ? 0x7cf08a : 0xd04040);
  tongue.visible = sim.alive && Math.sin(elapsed * 9) > 0.3;

  if (sim.apple) {
    apple.visible = true;
    const [ax, az] = toWorld(sim.apple.x, sim.apple.y);
    apple.position.set(ax, 0.42 + Math.sin(elapsed * 3) * 0.07, az);
    apple.rotation.y = elapsed * 1.2;
  } else apple.visible = false;

  camera.position.copy(camBase);
  if (shake > 0) {
    camera.position.x += (Math.random() - 0.5) * shake * 1.2;
    camera.position.y += (Math.random() - 0.5) * shake * 1.2;
  }
  renderer.render(scene, camera);
}

let last = performance.now();
let manual = false;
function frame(now) {
  const dt = Math.min(100, now - last);
  last = now;
  if (!manual) update(dt);
  draw();
  requestAnimationFrame(frame);
}

setMode(wrapMode);
show('title');
requestAnimationFrame(frame);

// ---------------------------------------------------------------------------
// Self-test: open the page with ?selftest to drive a scripted game.
// Results go to window.__selfTest, the #self-test-result block and the title.
// ---------------------------------------------------------------------------
function press(code) {
  window.dispatchEvent(new KeyboardEvent('keydown', { code, key: code, bubbles: true, cancelable: true }));
}
function advance(ms) {
  const stepMs = 10;
  for (let t = 0; t < ms; t += stepMs) update(stepMs);
}

function runSelfTest() {
  manual = true;
  try { localStorage.removeItem(STORE_KEY); localStorage.removeItem(MODE_KEY); } catch { /* ignore */ }
  setMode(false);
  const steps = [];
  const add = (step, passed, detail) => steps.push({ step, passed: !!passed, detail });

  // title screen with a demo snake
  const demoStart = { ...demo.head };
  advance(1000);
  const demoMoved = demo.steps > 0 || demo.head.x !== demoStart.x || demo.head.y !== demoStart.y;
  add('title', state === 'title' && demoMoved && !ui.title.classList.contains('hidden'),
    `title screen shown, demo snake took ${demo.steps} steps`);

  // start like a player
  press('Enter');
  const started = state === 'playing';
  const h0 = { ...player.head };
  advance(CFG.startInterval * 5 + 5);
  const dx = player.head.x - h0.x;
  add('move', started && dx === 5 && player.head.y === h0.y,
    `Enter started the game; snake moved ${dx} cells right in ${CFG.startInterval * 5} ms`);

  // turning with arrows and WASD
  press('KeyS');
  advance(player.interval);
  const turnedDown = player.dir.y === 1;
  press('ArrowLeft'); // allowed (down -> left)
  advance(player.interval);
  const turnedLeft = player.dir.x === -1;
  press('KeyD'); // reverse, must be ignored
  advance(player.interval);
  const noReverse = player.dir.x === -1 && player.alive;
  press('ArrowUp');
  advance(player.interval);
  add('turn', turnedDown && turnedLeft && noReverse && player.dir.y === -1,
    `S turned down, Left turned left, D (reverse) ignored, Up turned up`);

  // eat an apple placed right in front
  const before = { score: player.score, len: player.body.length, interval: player.interval };
  const n = player.nextCell(player.dir);
  player.apple = { x: n.x, y: n.y };
  advance(player.interval);
  const ate = player.score === before.score + CFG.appleScore && player.body.length === before.len + 1;
  const faster = player.interval < before.interval;
  add('act', ate && faster,
    `ate an apple: score ${before.score}→${player.score}, length ${before.len}→${player.body.length}, step ${before.interval}→${player.interval} ms`);

  // HUD
  draw();
  const hudOk = !ui.hud.classList.contains('hidden') && ui.score.textContent === String(player.score)
    && ui.best.textContent !== '' && /Walls|wrap/.test(ui.mode.textContent);
  add('hud', hudOk, `score "${ui.score.textContent}", best "${ui.best.textContent}", mode "${ui.mode.textContent}", ${ui.length.textContent} drawn`);

  // pause
  press('KeyP');
  const ph = { ...player.head };
  advance(1000);
  const held = state === 'paused' && player.head.x === ph.x && player.head.y === ph.y;
  press('Escape');
  advance(player.interval + 2);
  add('pause', held && state === 'playing' && (player.head.x !== ph.x || player.head.y !== ph.y),
    'P froze the snake for 1 s, Esc resumed it');

  // walls end the game
  let guard = 0;
  while (state === 'playing' && guard++ < 100) advance(player.interval);
  const scores = loadScores();
  add('wall', state === 'over' && player.deathCause === 'wall' && scores.length === 1 && scores[0].score === player.score,
    `ran into the wall: state "${state}", cause "${player.deathCause}", saved high score ${scores[0] ? scores[0].score : 'none'}`);

  // Tab -> wrap-around edges
  press('Tab');
  const wrapOn = wrapMode === true && rim.visible && !walls.visible;
  press('Enter');
  const wy = player.head.y;
  for (let i = 0; i < W + 3; i++) advance(player.interval);
  add('wrap', wrapOn && state === 'playing' && player.alive && player.head.y === wy,
    `Tab switched to wrap-around; snake crossed the right edge ${W + 3} steps and is still alive at x=${player.head.x}`);

  // self collision ends the game
  player.body = [{ x: 5, y: 5 }, { x: 4, y: 5 }, { x: 4, y: 6 }, { x: 5, y: 6 }, { x: 6, y: 6 }, { x: 6, y: 5 }, { x: 6, y: 4 }];
  player.prev = player.body.map((p) => ({ ...p }));
  player.dir = { ...DIRS.up };
  player.queue = [];
  press('ArrowLeft');
  press('ArrowDown');
  for (let i = 0; i < 3 && state === 'playing'; i++) advance(player.interval);
  add('self', state === 'over' && player.deathCause === 'self', `turned into its own body: cause "${player.deathCause}"`);

  // back to title, top-5 list
  press('Escape');
  for (let i = 0; i < 6; i++) submitScore(10 * (i + 1), false);
  renderScores(ui.scoreList, loadScores());
  const top = loadScores();
  add('highscores', state === 'title' && top.length === 5 && top[0].score === 60 && ui.scoreList.children.length === 5,
    `title screen lists top ${top.length}: ${top.map((s) => s.score).join(', ')}`);

  try { localStorage.removeItem(STORE_KEY); localStorage.removeItem(MODE_KEY); } catch { /* ignore */ }
  const result = { version: 1, steps };
  window.__selfTest = result;
  const pre = document.getElementById('self-test-result');
  pre.textContent = JSON.stringify(result, null, 2);
  pre.classList.remove('hidden');
  document.title = steps.every((s) => s.passed) ? 'SELF-TEST PASSED' : 'SELF-TEST FAILED';
  manual = false;
  return result;
}
window.runSelfTest = runSelfTest;
if (SELFTEST) setTimeout(runSelfTest, 50);
