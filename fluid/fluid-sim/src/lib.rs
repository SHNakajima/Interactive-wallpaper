use wasm_bindgen::prelude::*;

// JavaScriptから呼び出せるようにする
#[wasm_bindgen]
pub struct FluidSimulation {
    width: u32,
    height: u32,
    // 画像データ：RGBAの4つの数字 × 画素数
    buffer: Vec<u8>,
}

#[wasm_bindgen]
impl FluidSimulation {
    // コンストラクタ
    pub fn new(width: u32, height: u32) -> FluidSimulation {
        let size = (width * height * 4) as usize;
        let buffer = vec![0; size]; // 最初は真っ黒（0埋め）

        FluidSimulation {
            width,
            height,
            buffer,
        }
    }

    // 1フレームごとの更新処理（今はテスト用にグラデーションを作るだけ）
    pub fn update(&mut self, time: f32) {
        for y in 0..self.height {
            for x in 0..self.width {
                let index = ((y * self.width + x) * 4) as usize;

                // 簡単なアニメーション：時間と位置で色を変える
                let r = (x as f32 / self.width as f32 * 255.0) as u8;
                let g = (y as f32 / self.height as f32 * 255.0) as u8;
                let b = (time.sin().abs() * 255.0) as u8;

                self.buffer[index] = r;     // Red
                self.buffer[index + 1] = g; // Green
                self.buffer[index + 2] = b; // Blue
                self.buffer[index + 3] = 255; // Alpha
            }
        }
    }

    // JS側にメモリの場所（ポインタ）を教える関数
    pub fn image_ptr(&self) -> *const u8 {
        self.buffer.as_ptr()
    }
}
