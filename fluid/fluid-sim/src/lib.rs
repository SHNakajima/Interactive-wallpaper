use wasm_bindgen::prelude::*;

// シミュレーションの定数
const ITER: usize = 4;
const DIFFUSION: f32 = 0.001;
const VISCOSITY: f32 = 0.0001;

#[wasm_bindgen]
pub struct FluidSimulation {
    size: usize,
    dt: f32,
    s: Vec<f32>,
    vx: Vec<f32>,
    vy: Vec<f32>,
    s_prev: Vec<f32>,
    vx_prev: Vec<f32>,
    vy_prev: Vec<f32>,
    buffer: Vec<u8>,
}

#[wasm_bindgen]
impl FluidSimulation {
    pub fn new(size: usize) -> FluidSimulation {
        let len = size * size;
        FluidSimulation {
            size,
            dt: 0.1,
            s: vec![0.0; len],
            vx: vec![0.0; len],
            vy: vec![0.0; len],
            s_prev: vec![0.0; len],
            vx_prev: vec![0.0; len],
            vy_prev: vec![0.0; len],
            buffer: vec![0; len * 4],
        }
    }

    pub fn add_density(&mut self, x: usize, y: usize, amount: f32) {
        let index = self.ix(x, y);
        self.s[index] += amount;
    }

    pub fn add_velocity(&mut self, x: usize, y: usize, amount_x: f32, amount_y: f32) {
        let index = self.ix(x, y);
        self.vx[index] += amount_x;
        self.vy[index] += amount_y;
    }

    // ★修正ポイント: update関数はこれ1つだけにします（引数に time があるもの）
    pub fn update(&mut self, time: f32) {
        let n = self.size;

        diffuse(1, &mut self.vx_prev, &self.vx, VISCOSITY, self.dt, n);
        diffuse(2, &mut self.vy_prev, &self.vy, VISCOSITY, self.dt, n);
        project(
            &mut self.vx_prev,
            &mut self.vy_prev,
            &mut self.vx,
            &mut self.vy,
            n,
        );
        advect(
            1,
            &mut self.vx,
            &self.vx_prev,
            &self.vx_prev,
            &self.vy_prev,
            self.dt,
            n,
        );
        advect(
            2,
            &mut self.vy,
            &self.vy_prev,
            &self.vx_prev,
            &self.vy_prev,
            self.dt,
            n,
        );
        project(
            &mut self.vx,
            &mut self.vy,
            &mut self.vx_prev,
            &mut self.vy_prev,
            n,
        );
        diffuse(0, &mut self.s_prev, &self.s, DIFFUSION, self.dt, n);
        advect(0, &mut self.s, &self.s_prev, &self.vx, &self.vy, self.dt, n);

        self.render_buffer(time);

        // ★修正点1: 減衰を少し強める (0.98 -> 0.96)
        // これで古いインクが早く消え、残像が残りづらくなります
        for i in 0..self.s.len() {
            self.s[i] *= 0.96;
            self.vx[i] *= 0.96;
            self.vy[i] *= 0.96;
        }
    }

    pub fn image_ptr(&self) -> *const u8 {
        self.buffer.as_ptr()
    }

    // 引数 time を受け取る render_buffer
    fn render_buffer(&mut self, time: f32) {
        for i in 0..(self.size * self.size) {
            let density = self.s[i];

            // 閾値
            if density < 0.05 {
                let idx = i * 4;
                self.buffer[idx] = 0;
                self.buffer[idx + 1] = 0;
                self.buffer[idx + 2] = 0;
                self.buffer[idx + 3] = 0;
                continue;
            }

            // ★修正点2: 色の計算
            // time * 0.1 でゆっくり変化、density * 0.01 で濃淡のグラデーション
            let hue = ((time * 0.1) + (density * 0.02)) % 1.0;

            // 彩度(S): 0.8 (鮮やかに)
            // 明度(V): density に応じて明るくするが、上限を設けないと白飛びする
            // 前回の 0.5 制限を撤廃し、自然なカーブ(tanh)で明るくします
            let val = (density * 0.05).tanh();

            let (r, g, b) = hsv_to_rgb(hue, 0.8, val);

            // ★修正点3: Alpha（透明度）を復活させる
            // 前回は 30 でしたが、150 くらいまで許容します。これで色がはっきり出ます。
            let alpha = (density * 10.0).min(150.0) as u8;

            let idx = i * 4;
            self.buffer[idx] = r;
            self.buffer[idx + 1] = g;
            self.buffer[idx + 2] = b;
            self.buffer[idx + 3] = alpha;
        }
    }
    fn ix(&self, x: usize, y: usize) -> usize {
        let x = x.clamp(0, self.size - 1);
        let y = y.clamp(0, self.size - 1);
        x + y * self.size
    }
}

// --- ヘルパー関数 ---

fn hsv_to_rgb(h: f32, s: f32, v: f32) -> (u8, u8, u8) {
    let i = (h * 6.0).floor() as i32;
    let f = h * 6.0 - i as f32;
    let p = v * (1.0 - s);
    let q = v * (1.0 - f * s);
    let t = v * (1.0 - (1.0 - f) * s);

    let (r_f, g_f, b_f) = match i % 6 {
        0 => (v, t, p),
        1 => (q, v, p),
        2 => (p, v, t),
        3 => (p, q, v),
        4 => (t, p, v),
        _ => (v, p, q),
    };

    (
        (r_f * 255.0) as u8,
        (g_f * 255.0) as u8,
        (b_f * 255.0) as u8,
    )
}

fn set_bnd(b: usize, x: &mut [f32], n: usize) {
    for i in 1..n - 1 {
        x[i + 0 * n] = if b == 2 { -x[i + 1 * n] } else { x[i + 1 * n] };
        x[i + (n - 1) * n] = if b == 2 {
            -x[i + (n - 2) * n]
        } else {
            x[i + (n - 2) * n]
        };
    }
    for j in 1..n - 1 {
        x[0 + j * n] = if b == 1 { -x[1 + j * n] } else { x[1 + j * n] };
        x[(n - 1) + j * n] = if b == 1 {
            -x[(n - 2) + j * n]
        } else {
            x[(n - 2) + j * n]
        };
    }

    x[0 + 0 * n] = 0.5 * (x[1 + 0 * n] + x[0 + 1 * n]);
    x[0 + (n - 1) * n] = 0.5 * (x[1 + (n - 1) * n] + x[0 + (n - 2) * n]);
    x[(n - 1) + 0 * n] = 0.5 * (x[(n - 2) + 0 * n] + x[(n - 1) + 1 * n]);
    x[(n - 1) + (n - 1) * n] = 0.5 * (x[(n - 2) + (n - 1) * n] + x[(n - 1) + (n - 2) * n]);
}

fn lin_solve(b: usize, x: &mut [f32], x0: &[f32], a: f32, c: f32, n: usize) {
    let c_recip = 1.0 / c;
    for _ in 0..ITER {
        for j in 1..n - 1 {
            for i in 1..n - 1 {
                x[i + j * n] = (x0[i + j * n]
                    + a * (x[i + 1 + j * n]
                        + x[i - 1 + j * n]
                        + x[i + (j + 1) * n]
                        + x[i + (j - 1) * n]))
                    * c_recip;
            }
        }
        set_bnd(b, x, n);
    }
}

fn diffuse(b: usize, x: &mut [f32], x0: &[f32], diff: f32, dt: f32, n: usize) {
    let a = dt * diff * (n - 2) as f32 * (n - 2) as f32;
    lin_solve(b, x, x0, a, 1.0 + 4.0 * a, n);
}

fn project(veloc_x: &mut [f32], veloc_y: &mut [f32], p: &mut [f32], div: &mut [f32], n: usize) {
    for j in 1..n - 1 {
        for i in 1..n - 1 {
            div[i + j * n] = -0.5
                * (veloc_x[i + 1 + j * n] - veloc_x[i - 1 + j * n] + veloc_y[i + (j + 1) * n]
                    - veloc_y[i + (j - 1) * n])
                / n as f32;
            p[i + j * n] = 0.0;
        }
    }
    set_bnd(0, div, n);
    set_bnd(0, p, n);
    lin_solve(0, p, div, 1.0, 4.0, n);

    for j in 1..n - 1 {
        for i in 1..n - 1 {
            veloc_x[i + j * n] -= 0.5 * (p[i + 1 + j * n] - p[i - 1 + j * n]) * n as f32;
            veloc_y[i + j * n] -= 0.5 * (p[i + (j + 1) * n] - p[i + (j - 1) * n]) * n as f32;
        }
    }
    set_bnd(1, veloc_x, n);
    set_bnd(2, veloc_y, n);
}

fn advect(
    b: usize,
    d: &mut [f32],
    d0: &[f32],
    veloc_x: &[f32],
    veloc_y: &[f32],
    dt: f32,
    n: usize,
) {
    let mut i0: f32;
    let mut i1: f32;
    let mut j0: f32;
    let mut j1: f32;

    let dtx = dt * (n - 2) as f32;
    let dty = dt * (n - 2) as f32;

    let mut s0: f32;
    let mut s1: f32;
    let mut t0: f32;
    let mut t1: f32;

    let n_float = n as f32;

    for j in 1..n - 1 {
        for i in 1..n - 1 {
            let mut x = i as f32 - dtx * veloc_x[i + j * n];
            let mut y = j as f32 - dty * veloc_y[i + j * n];

            if x < 0.5 {
                x = 0.5;
            }
            if x > n_float - 1.5 {
                x = n_float - 1.5;
            }
            i0 = x.floor();
            i1 = i0 + 1.0;

            if y < 0.5 {
                y = 0.5;
            }
            if y > n_float - 1.5 {
                y = n_float - 1.5;
            }
            j0 = y.floor();
            j1 = j0 + 1.0;

            s1 = x - i0;
            s0 = 1.0 - s1;
            t1 = y - j0;
            t0 = 1.0 - t1;

            let i0_u = i0 as usize;
            let i1_u = i1 as usize;
            let j0_u = j0 as usize;
            let j1_u = j1 as usize;

            d[i + j * n] = s0 * (t0 * d0[i0_u + j0_u * n] + t1 * d0[i0_u + j1_u * n])
                + s1 * (t0 * d0[i1_u + j0_u * n] + t1 * d0[i1_u + j1_u * n]);
        }
    }
    set_bnd(b, d, n);
}
