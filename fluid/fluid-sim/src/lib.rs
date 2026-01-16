use wasm_bindgen::prelude::*;

// シミュレーションの定数（パラメータ）
const ITER: usize = 4; // 精度（高いほど正確だが重い。4-10くらいが良い）
const DIFFUSION: f32 = 0.001; // 拡散率（インクの広がりやすさ）
const VISCOSITY: f32 = 0.0001; // 粘性（水のねばりけ）

#[wasm_bindgen]
pub struct FluidSimulation {
    size: usize,        // グリッドの一辺のサイズ (N)
    dt: f32,            // 1フレームの時間刻み
    
    // 現在の状態
    s: Vec<f32>,        // Density (インクの濃さ)
    vx: Vec<f32>,       // Velocity X (横方向の風)
    vy: Vec<f32>,       // Velocity Y (縦方向の風)

    // 1つ前の状態（計算用）
    s_prev: Vec<f32>,
    vx_prev: Vec<f32>,
    vy_prev: Vec<f32>,

    // 描画用のバッファ (RGBA)
    buffer: Vec<u8>,
}

#[wasm_bindgen]
impl FluidSimulation {
    // コンストラクタ
    pub fn new(size: usize) -> FluidSimulation {
        let len = size * size;
        FluidSimulation {
            size,
            dt: 0.1, // 時間の進み具合
            s: vec![0.0; len],
            vx: vec![0.0; len],
            vy: vec![0.0; len],
            s_prev: vec![0.0; len],
            vx_prev: vec![0.0; len],
            vy_prev: vec![0.0; len],
            buffer: vec![0; len * 4],
        }
    }

    // JSからマウス操作を受け取る関数
    // x, y: 座標, amount: インク量, amount_x/y: 風の強さ
    pub fn add_density(&mut self, x: usize, y: usize, amount: f32) {
        let index = self.ix(x, y);
        self.s[index] += amount;
    }

    pub fn add_velocity(&mut self, x: usize, y: usize, amount_x: f32, amount_y: f32) {
        let index = self.ix(x, y);
        self.vx[index] += amount_x;
        self.vy[index] += amount_y;
    }

    // 毎フレームの更新処理
    pub fn update(&mut self) {
        let n = self.size;
        
        // 1. Velocity（速度場）の更新
        diffuse(1, &mut self.vx_prev, &self.vx, VISCOSITY, self.dt, n);
        diffuse(2, &mut self.vy_prev, &self.vy, VISCOSITY, self.dt, n);
        
        project(&mut self.vx_prev, &mut self.vy_prev, &mut self.vx, &mut self.vy, n);
        
        advect(1, &mut self.vx, &self.vx_prev, &self.vx_prev, &self.vy_prev, self.dt, n);
        advect(2, &mut self.vy, &self.vy_prev, &self.vx_prev, &self.vy_prev, self.dt, n);
        
        project(&mut self.vx, &mut self.vy, &mut self.vx_prev, &mut self.vy_prev, n);

        // 2. Density（インク）の更新
        diffuse(0, &mut self.s_prev, &self.s, DIFFUSION, self.dt, n);
        advect(0, &mut self.s, &self.s_prev, &self.vx, &self.vy, self.dt, n);

        // 3. 描画データの作成 (Density -> RGBA)
        self.render_buffer();
        
        // 少しずつインクと速度を減衰させる（放っておくと消えるように）
        for i in 0..self.s.len() {
            self.s[i] *= 0.99;
            self.vx[i] *= 0.99;
            self.vy[i] *= 0.99;
        }
    }
    
    // 描画バッファへのポインタ
    pub fn image_ptr(&self) -> *const u8 {
        self.buffer.as_ptr()
    }

    // Densityを色に変換してバッファに詰める
    fn render_buffer(&mut self) {
        for i in 0..(self.size * self.size) {
            let density = self.s[i];
            
            // --- 色の計算 ---
            // 密度(density)に応じて、暗い青 -> 明るいシアン -> 白 に変化させる
            let val = density;

            // R: 少なめ（青みを強調）
            let r = (val * 0.5).min(255.0) as u8;
            // G: 少し緑を入れるとシアンっぽくなる
            let g = (val * 1.2).min(255.0) as u8;
            // B: 強めに入れる
            let b = (val * 2.0).min(255.0) as u8;

            // インデックス計算
            let idx = i * 4;
            self.buffer[idx] = r;
            self.buffer[idx + 1] = g;
            self.buffer[idx + 2] = b;
            self.buffer[idx + 3] = 255; // Alpha (常に不透明)
        }
    }

    // 2次元座標(x,y)を1次元インデックスに変換
    fn ix(&self, x: usize, y: usize) -> usize {
        // 範囲外アクセス防止
        let x = x.clamp(0, self.size - 1);
        let y = y.clamp(0, self.size - 1);
        x + y * self.size
    }
}

// --- 以下、物理計算のヘルパー関数（Stable Fluidsの中身） ---
// ※ 複雑な数式ですが、「そういうもの」として扱ってOKです

fn set_bnd(b: usize, x: &mut [f32], n: usize) {
    // 壁の境界条件を処理する（壁に当たると反射する等）
    for i in 1..n-1 {
        x[i + 0 * n] = if b == 2 { -x[i + 1 * n] } else { x[i + 1 * n] };
        x[i + (n-1) * n] = if b == 2 { -x[i + (n-2) * n] } else { x[i + (n-2) * n] };
    }
    for j in 1..n-1 {
        x[0 + j * n] = if b == 1 { -x[1 + j * n] } else { x[1 + j * n] };
        x[(n-1) + j * n] = if b == 1 { -x[(n-2) + j * n] } else { x[(n-2) + j * n] };
    }
    
    // 四隅の処理
    x[0 + 0 * n] = 0.5 * (x[1 + 0 * n] + x[0 + 1 * n]);
    x[0 + (n-1) * n] = 0.5 * (x[1 + (n-1) * n] + x[0 + (n-2) * n]);
    x[(n-1) + 0 * n] = 0.5 * (x[(n-2) + 0 * n] + x[(n-1) + 1 * n]);
    x[(n-1) + (n-1) * n] = 0.5 * (x[(n-2) + (n-1) * n] + x[(n-1) + (n-2) * n]);
}

fn lin_solve(b: usize, x: &mut [f32], x0: &[f32], a: f32, c: f32, n: usize) {
    let c_recip = 1.0 / c;
    for _ in 0..ITER {
        for j in 1..n-1 {
            for i in 1..n-1 {
                x[i + j * n] = (x0[i + j * n]
                    + a * (x[i + 1 + j * n]
                        + x[i - 1 + j * n]
                        + x[i + (j + 1) * n]
                        + x[i + (j - 1) * n])) * c_recip;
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
    for j in 1..n-1 {
        for i in 1..n-1 {
            div[i + j * n] = -0.5 * (veloc_x[i + 1 + j * n] - veloc_x[i - 1 + j * n]
                + veloc_y[i + (j + 1) * n] - veloc_y[i + (j - 1) * n])
                / n as f32;
            p[i + j * n] = 0.0;
        }
    }
    set_bnd(0, div, n);
    set_bnd(0, p, n);
    lin_solve(0, p, div, 1.0, 4.0, n);

    for j in 1..n-1 {
        for i in 1..n-1 {
            veloc_x[i + j * n] -= 0.5 * (p[i + 1 + j * n] - p[i - 1 + j * n]) * n as f32;
            veloc_y[i + j * n] -= 0.5 * (p[i + (j + 1) * n] - p[i + (j - 1) * n]) * n as f32;
        }
    }
    set_bnd(1, veloc_x, n);
    set_bnd(2, veloc_y, n);
}

fn advect(b: usize, d: &mut [f32], d0: &[f32], veloc_x: &[f32], veloc_y: &[f32], dt: f32, n: usize) {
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

    for j in 1..n-1 {
        for i in 1..n-1 {
            let mut x = i as f32 - dtx * veloc_x[i + j * n];
            let mut y = j as f32 - dty * veloc_y[i + j * n];

            if x < 0.5 { x = 0.5; }
            if x > n_float - 1.5 { x = n_float - 1.5; }
            i0 = x.floor();
            i1 = i0 + 1.0;

            if y < 0.5 { y = 0.5; }
            if y > n_float - 1.5 { y = n_float - 1.5; }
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