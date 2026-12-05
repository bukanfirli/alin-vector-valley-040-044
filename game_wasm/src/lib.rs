mod linalg;

use linalg::{trainer_can_see, Vec2};
use serde::{Deserialize, Serialize};
use wasm_bindgen::prelude::*;

const WIDTH: usize = 240;
const HEIGHT: usize = 160;
const BTN_UP: u8 = 1 << 0;
const BTN_DOWN: u8 = 1 << 1;
const BTN_LEFT: u8 = 1 << 2;
const BTN_RIGHT: u8 = 1 << 3;

// Sirkuit oval 15x10 tile (tiap tile 16x16 piksel).
// 0 = Aspal Sirkuit
// 1 = Pembatas (beton di tepi luar / rumput + kerb di infield) -> Sliding Collision
// 2 = Bercak OLI (Drift Inersia)
// 3 = Garis start/finish (aspal biasa)
const MAP: [[u8; 15]; 10] = [
    [1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1],
    [1, 0, 0, 0, 0, 0, 2, 2, 0, 0, 0, 0, 0, 0, 1],
    [1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 2, 0, 0, 1],
    [1, 0, 0, 1, 1, 1, 1, 1, 1, 1, 1, 1, 0, 0, 1],
    [1, 2, 0, 1, 1, 1, 1, 1, 1, 1, 1, 1, 0, 2, 1],
    [1, 2, 0, 1, 1, 1, 1, 1, 1, 1, 1, 1, 0, 2, 1],
    [1, 0, 0, 1, 1, 1, 1, 1, 1, 1, 1, 1, 0, 0, 1],
    [1, 0, 0, 0, 0, 0, 0, 3, 0, 0, 0, 0, 0, 0, 1],
    [1, 0, 0, 0, 0, 0, 0, 3, 0, 0, 2, 2, 0, 0, 1],
    [1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1],
];

// Posisi awal (pojok kiri-atas sprite 16x16).
const PLAYER_START: (f32, f32) = (32.0, 112.0);
const POLICE_START: (f32, f32) = (192.0, 20.0);

// Delapan waypoint di tengah jalur sirkuit (koordinat pusat sprite).
// Dipakai polisi saat garis pandang ke pemain terhalang infield.
const WP_N: usize = 8;
const WAYPOINTS: [(f32, f32); WP_N] = [
    (32.0, 32.0),
    (120.0, 32.0),
    (208.0, 32.0),
    (208.0, 80.0),
    (208.0, 128.0),
    (120.0, 128.0),
    (32.0, 128.0),
    (32.0, 80.0),
];

// Parameter fisika pemain (sama seperti starter kit).
const PLAYER_SPEED: f32 = 1.5;
const OIL_TOP_SPEED: f32 = 1.6;
const OIL_GRIP: f32 = 0.1;

// Parameter polisi.
const POLICE_SPEED: f32 = 1.4;
const POLICE_GRIP: f32 = 0.12; // interpolasi kecepatan di aspal
const POLICE_OIL_GRIP: f32 = 0.015; // di oli hampir tidak bisa belok
const CATCH_RADIUS: f32 = 11.0;

#[allow(dead_code)]
#[derive(Serialize, Deserialize)]
pub struct SaveState {
    pub pos_x: f32,
    pub pos_y: f32,
    pub map_id: String,
}

#[wasm_bindgen]
pub struct GameEngine {
    buffer: Vec<u8>,
    bg: Vec<u8>,
    player_pos: Vec2,
    player_vel: Vec2,
    trainer_pos: Vec2,
    trainer_vel: Vec2,
    trainer_dir: Vec2,
    wp_idx: usize,
    spotted: bool,
    on_oil: bool,
    caught_count: u32,
    input_mask: u8,
}

#[wasm_bindgen]
impl GameEngine {
    #[wasm_bindgen(constructor)]
    pub fn new(pos_x: f32, pos_y: f32) -> Self {
        let bg = build_track();
        let mut engine = Self {
            buffer: bg.clone(),
            bg,
            player_pos: Vec2::new(pos_x, pos_y),
            player_vel: Vec2::new(0.0, 0.0),
            trainer_pos: Vec2::new(POLICE_START.0, POLICE_START.1),
            trainer_vel: Vec2::new(0.0, 0.0),
            trainer_dir: Vec2::new(-1.0, 0.0),
            wp_idx: 2,
            spotted: false,
            on_oil: false,
            caught_count: 0,
            input_mask: 0,
        };
        // Progres lama dari peta sebelumnya bisa jatuh di dalam pembatas: kembalikan ke garis start.
        if engine.hits_wall(pos_x, pos_y) {
            engine.player_pos = Vec2::new(PLAYER_START.0, PLAYER_START.1);
        }
        engine.render();
        engine
    }

    pub fn set_input(&mut self, mask: u8) {
        self.input_mask = mask;
    }

    pub fn get_buffer_ptr(&self) -> *const u8 {
        self.buffer.as_ptr()
    }

    pub fn is_spotted(&self) -> bool {
        self.spotted
    }

    pub fn is_on_oil(&self) -> bool {
        self.on_oil
    }

    pub fn get_caught_count(&self) -> u32 {
        self.caught_count
    }

    pub fn get_pos_x(&self) -> f32 {
        self.player_pos.x
    }

    pub fn get_pos_y(&self) -> f32 {
        self.player_pos.y
    }

    pub fn get_vel_x(&self) -> f32 {
        self.player_vel.x
    }

    pub fn get_vel_y(&self) -> f32 {
        self.player_vel.y
    }

    pub fn get_trainer_x(&self) -> f32 {
        self.trainer_pos.x
    }

    pub fn get_trainer_y(&self) -> f32 {
        self.trainer_pos.y
    }

    pub fn get_trainer_dir_x(&self) -> f32 {
        self.trainer_dir.x
    }

    pub fn get_trainer_dir_y(&self) -> f32 {
        self.trainer_dir.y
    }

    pub fn update(&mut self) {
        let mut input = Vec2::new(0.0, 0.0);
        if self.input_mask & BTN_UP != 0 {
            input.y -= 1.0;
        }
        if self.input_mask & BTN_DOWN != 0 {
            input.y += 1.0;
        }
        if self.input_mask & BTN_LEFT != 0 {
            input.x -= 1.0;
        }
        if self.input_mask & BTN_RIGHT != 0 {
            input.x += 1.0;
        }

        // Pemain: di aspal kecepatan = arah input; di oli kecepatan hanya
        // diinterpolasi pelan menuju target sehingga mobil terus meluncur (inersia).
        let tile = self.tile_at(self.player_pos.x + 8.0, self.player_pos.y + 8.0);
        self.on_oil = tile == 2;
        if self.on_oil {
            if input.norm() > 0.0 {
                let target = input.normalize().scale(OIL_TOP_SPEED);
                self.player_vel = self
                    .player_vel
                    .add(target.sub(self.player_vel).scale(OIL_GRIP));
            }
        } else {
            self.player_vel = input.normalize().scale(PLAYER_SPEED);
        }

        let (pos, vel) = self.step_body(self.player_pos, self.player_vel);
        self.player_pos = pos;
        self.player_vel = vel;

        self.update_police();

        // Radar polisi: jarak + sudut pandang (dot product) dan tidak terhalang infield.
        let pc = self.trainer_pos.add(Vec2::new(8.0, 8.0));
        let ppc = self.player_pos.add(Vec2::new(8.0, 8.0));
        self.spotted = trainer_can_see(
            self.trainer_pos,
            self.trainer_dir,
            self.player_pos,
            72.0,
            60.0,
        ) && self.line_clear(pc, ppc);

        // Tertangkap: jarak ke polisi (norma) di bawah radius tangkap.
        if self.trainer_pos.sub(self.player_pos).norm() < CATCH_RADIUS {
            self.caught_count += 1;
            self.reset_chase();
        }

        self.render();
    }
}

impl GameEngine {
    fn reset_chase(&mut self) {
        self.player_pos = Vec2::new(PLAYER_START.0, PLAYER_START.1);
        self.player_vel = Vec2::new(0.0, 0.0);
        self.trainer_pos = Vec2::new(POLICE_START.0, POLICE_START.1);
        self.trainer_vel = Vec2::new(0.0, 0.0);
        self.trainer_dir = Vec2::new(-1.0, 0.0);
        self.wp_idx = 2;
        self.spotted = false;
        self.on_oil = false;
    }

    /// Menggerakkan benda dengan tabrakan dinding: komponen kecepatan yang
    /// menembus dinding dibuang lewat `slide_along_wall` (proyeksi ortogonal).
    fn step_body(&self, pos: Vec2, vel: Vec2) -> (Vec2, Vec2) {
        let mut vel = vel;
        let mut next = pos.add(vel);
        if self.hits_wall(next.x, pos.y) {
            vel = vel.slide_along_wall(Vec2::new(1.0, 0.0));
            next.x = pos.x;
        }
        if self.hits_wall(next.x, next.y) {
            vel = vel.slide_along_wall(Vec2::new(0.0, 1.0));
            next.y = pos.y;
        }
        (next, vel)
    }

    fn update_police(&mut self) {
        let pc = self.trainer_pos.add(Vec2::new(8.0, 8.0));
        let ppc = self.player_pos.add(Vec2::new(8.0, 8.0));
        let target = self.police_target(pc, ppc);

        // Vektor kejar: arah satuan menuju target dikali kecepatan maksimum polisi.
        let desired = target.sub(pc).normalize().scale(POLICE_SPEED);
        // Di oli polisi juga kehilangan grip: kecepatan hampir tidak bisa diubah.
        let grip = if self.tile_at(pc.x, pc.y) == 2 {
            POLICE_OIL_GRIP
        } else {
            POLICE_GRIP
        };
        self.trainer_vel = self
            .trainer_vel
            .add(desired.sub(self.trainer_vel).scale(grip));

        let (pos, vel) = self.step_body(self.trainer_pos, self.trainer_vel);
        self.trainer_pos = pos;
        self.trainer_vel = vel;

        // Arah hadap mengikuti vektor satuan kecepatan.
        if self.trainer_vel.norm() > 0.05 {
            self.trainer_dir = self.trainer_vel.normalize();
        }
    }

    /// Titik tujuan polisi: langsung ke pemain bila garis pandang bebas,
    /// jika tidak ikuti waypoint sirkuit lewat arah putar terpendek.
    fn police_target(&mut self, pc: Vec2, ppc: Vec2) -> Vec2 {
        if self.line_clear(pc, ppc) {
            self.wp_idx = nearest_waypoint_ahead(pc, self.trainer_vel);
            return ppc;
        }

        let goal = nearest_waypoint_ahead(ppc, Vec2::new(0.0, 0.0));
        let fwd = (goal + WP_N - self.wp_idx) % WP_N;
        let back = (self.wp_idx + WP_N - goal) % WP_N;
        let step = if fwd <= back { 1 } else { WP_N - 1 };

        let wp = waypoint(self.wp_idx);
        if pc.sub(wp).norm() < 14.0 && self.wp_idx != goal {
            self.wp_idx = (self.wp_idx + step) % WP_N;
        }
        waypoint(self.wp_idx)
    }

    /// Garis pandang bebas jika tidak ada tile pembatas di sepanjang segmen a -> b.
    fn line_clear(&self, a: Vec2, b: Vec2) -> bool {
        let d = b.sub(a);
        let steps = (d.norm() / 4.0).ceil() as i32;
        for i in 1..steps {
            let p = a.add(d.scale(i as f32 / steps as f32));
            if self.is_solid(p.x, p.y) {
                return false;
            }
        }
        true
    }

    fn tile_at(&self, px: f32, py: f32) -> u8 {
        let tx = (px.floor() as i32).div_euclid(16).clamp(0, 14) as usize;
        let ty = (py.floor() as i32).div_euclid(16).clamp(0, 9) as usize;
        MAP[ty][tx]
    }

    fn is_solid(&self, px: f32, py: f32) -> bool {
        self.tile_at(px, py) == 1
    }

    fn hits_wall(&self, x: f32, y: f32) -> bool {
        let min_x = x + 2.0;
        let max_x = x + 13.9;
        let min_y = y + 2.0;
        let max_y = y + 13.9;
        self.is_solid(min_x, min_y)
            || self.is_solid(max_x, min_y)
            || self.is_solid(min_x, max_y)
            || self.is_solid(max_x, max_y)
    }

    fn draw_rect(&mut self, x: i32, y: i32, w: i32, h: i32, rgba: [u8; 4]) {
        for dy in 0..h {
            for dx in 0..w {
                let (px, py) = (x + dx, y + dy);
                if px >= 0 && px < WIDTH as i32 && py >= 0 && py < HEIGHT as i32 {
                    let idx = ((py as usize) * WIDTH + (px as usize)) * 4;
                    self.buffer[idx..idx + 4].copy_from_slice(&rgba);
                }
            }
        }
    }

    // Latar sirkuit sudah digambar sekali (bg). Mobil Porsche dan polisi digambar
    // oleh index.html; di sini hanya tanda "!" saat polisi mendeteksi pemain.
    fn render(&mut self) {
        self.buffer.copy_from_slice(&self.bg);
        if self.spotted {
            let (tx, ty) = (self.trainer_pos.x as i32, self.trainer_pos.y as i32);
            self.draw_rect(tx + 6, ty - 12, 4, 8, [255, 50, 50, 255]);
            self.draw_rect(tx + 6, ty - 2, 4, 2, [255, 50, 50, 255]);
        }
    }
}

// ==========================================
// Waypoint dan pembantu polisi
// ==========================================
fn waypoint(i: usize) -> Vec2 {
    Vec2::new(WAYPOINTS[i].0, WAYPOINTS[i].1)
}

/// Waypoint terdekat dari `p`. Jika `heading` bukan vektor nol, hanya waypoint yang
/// berada di depan arah gerak (hasil kali titik > 0) yang dipertimbangkan.
fn nearest_waypoint_ahead(p: Vec2, heading: Vec2) -> usize {
    let use_heading = heading.norm() > 0.05;
    let mut best = 0;
    let mut best_d = f32::MAX;
    for i in 0..WP_N {
        let to = waypoint(i).sub(p);
        if use_heading && to.dot(heading) < 0.0 {
            continue;
        }
        let d = to.norm();
        if d < best_d {
            best_d = d;
            best = i;
        }
    }
    best
}

// ==========================================
// Penggambar latar sirkuit (satu kali saat game dibuat)
// ==========================================
fn map_at(tx: i32, ty: i32) -> u8 {
    if tx < 0 || ty < 0 || tx >= 15 || ty >= 10 {
        1
    } else {
        MAP[ty as usize][tx as usize]
    }
}

fn hash(x: i32, y: i32) -> u32 {
    let mut h = (x as u32).wrapping_mul(374_761_393) ^ (y as u32).wrapping_mul(668_265_263);
    h = (h ^ (h >> 13)).wrapping_mul(1_274_126_177);
    h ^ (h >> 16)
}

fn rgb(r: i32, g: i32, b: i32) -> [u8; 3] {
    [r.clamp(0, 255) as u8, g.clamp(0, 255) as u8, b.clamp(0, 255) as u8]
}

fn asphalt_pixel(x: i32, y: i32) -> [u8; 3] {
    let n = (hash(x, y) & 7) as i32 - 4;
    // Garis tengah putus-putus di lurusan atas, bawah, kiri, dan kanan.
    let on_h = (y == 31 || y == 32 || y == 127 || y == 128) && (48..192).contains(&x);
    let on_v = (x == 31 || x == 32 || x == 207 || x == 208) && (48..112).contains(&y);
    if (on_h && (x / 8) % 2 == 0) || (on_v && (y / 8) % 2 == 0) {
        return rgb(214, 214, 200);
    }
    rgb(64 + n, 66 + n, 74 + n)
}

/// Medan oli (metaball): bercak pada tile yang bersebelahan menyatu jadi satu genangan.
fn oil_field(x: i32, y: i32) -> f32 {
    let (tx, ty) = (x / 16, y / 16);
    let mut f = 0.0;
    for oy in -1..=1 {
        for ox in -1..=1 {
            if map_at(tx + ox, ty + oy) == 2 {
                let cx = (tx + ox) * 16 + 8;
                let cy = (ty + oy) * 16 + 8;
                let d2 = ((x - cx) * (x - cx) + (y - cy) * (y - cy)) as f32;
                f += (1.0 - d2 / 144.0).max(0.0);
            }
        }
    }
    f
}

fn track_pixel(x: i32, y: i32) -> [u8; 3] {
    let (tx, ty) = (x / 16, y / 16);
    let (dx, dy) = (x % 16, y % 16);
    let n = (hash(x, y) & 7) as i32 - 4;

    match map_at(tx, ty) {
        1 => {
            let border = tx == 0 || ty == 0 || tx == 14 || ty == 9;
            let faces_track = |nx: i32, ny: i32| map_at(tx + nx, ty + ny) != 1;
            // Kerb merah-putih setebal 4 px di sisi yang menghadap aspal.
            let along = if dy < 4 && faces_track(0, -1) || dy >= 12 && faces_track(0, 1) {
                Some(x)
            } else if dx < 4 && faces_track(-1, 0) || dx >= 12 && faces_track(1, 0) {
                Some(y)
            } else {
                None
            };
            match along {
                Some(a) if (a / 4) % 2 == 0 => rgb(214, 40, 48),
                Some(_) => rgb(238, 238, 242),
                None if border => rgb(100 + n, 104 + n, 116 + n),
                None => {
                    let mow = if (y / 8) % 2 == 0 { 8 } else { 0 };
                    rgb(32 + n, 108 + n + mow, 56 + n)
                }
            }
        }
        2 => {
            let f = oil_field(x, y) + ((hash(x / 2, y / 2) & 15) as f32 - 7.5) * 0.01;
            if f > 0.5 {
                let band = (x + 2 * y) % 19;
                if f < 0.58 {
                    rgb(10, 9, 16)
                } else if band < 2 {
                    rgb(96, 58, 150)
                } else if band < 4 {
                    rgb(28, 96, 118)
                } else {
                    rgb(16 + n, 14 + n, 26 + n)
                }
            } else {
                asphalt_pixel(x, y)
            }
        }
        3 => {
            if (x / 4 + y / 4) % 2 == 0 {
                rgb(20, 20, 24)
            } else {
                rgb(240, 240, 240)
            }
        }
        _ => asphalt_pixel(x, y),
    }
}

fn build_track() -> Vec<u8> {
    let mut bg = vec![255u8; WIDTH * HEIGHT * 4];
    for y in 0..HEIGHT as i32 {
        for x in 0..WIDTH as i32 {
            let c = track_pixel(x, y);
            let i = ((y as usize) * WIDTH + x as usize) * 4;
            bg[i] = c[0];
            bg[i + 1] = c[1];
            bg[i + 2] = c[2];
        }
    }
    bg
}

// ==========================================
// UJI UNIT TAMBAHAN (cargo test)
// ==========================================
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn oil_keeps_momentum_after_release() {
        // Mulai di tengah bercak oli atas (baris 1, kolom 6).
        let mut g = GameEngine::new(96.0, 16.0);
        g.set_input(BTN_RIGHT);
        for _ in 0..10 {
            g.update();
        }
        assert!(g.is_on_oil());
        let v1 = g.get_vel_x();
        assert!(v1 > 0.3);

        g.set_input(0);
        g.update();
        assert!(g.is_on_oil());
        assert!((g.get_vel_x() - v1).abs() < 1e-4, "kecepatan harus tetap (inersia)");
    }

    #[test]
    fn wall_progress_is_moved_to_start() {
        let g = GameEngine::new(0.0, 0.0); // di dalam pembatas
        assert_eq!((g.get_pos_x(), g.get_pos_y()), PLAYER_START);
    }

    #[test]
    fn police_chases_idle_player_around_the_loop() {
        let mut g = GameEngine::new(PLAYER_START.0, PLAYER_START.1);
        g.set_input(0);
        for _ in 0..1500 {
            g.update();
        }
        assert!(g.get_caught_count() >= 1, "polisi harus berhasil menangkap");
    }

    #[test]
    fn police_does_not_enter_walls() {
        let mut g = GameEngine::new(PLAYER_START.0, PLAYER_START.1);
        g.set_input(BTN_UP);
        for _ in 0..2000 {
            g.update();
            let t = Vec2::new(g.get_trainer_x(), g.get_trainer_y());
            assert!(!g.hits_wall(t.x, t.y), "polisi tertanam di dinding: {:?}", t);
        }
    }
}