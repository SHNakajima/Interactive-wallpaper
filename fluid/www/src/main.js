import init, { FluidSimulation } from "fluid-sim";

// RustのWasmメモリ自体を読み込むための準備
import wasmUrl from "fluid-sim/fluid_sim_bg.wasm?url";

async function run() {
  // 1. Wasmモジュールを初期化
  const wasm = await init(wasmUrl);

  // 2. シミュレーション設定
  const width = 600; // 処理落ちしないよう一旦小さめで
  const height = 600;
  const sim = FluidSimulation.new(width, height);

  // 3. Canvas設定
  const canvas = document.getElementById("canvas");
  canvas.width = width;
  canvas.height = height;
  const ctx = canvas.getContext("2d");

  // 画像データを格納するImageDataオブジェクトを作成
  const imageData = ctx.createImageData(width, height);

  let startTime = Date.now();

  function render() {
    // A. Rust側で計算（更新）
    const time = (Date.now() - startTime) / 1000;
    sim.update(time);

    // B. Rustのメモリから画像データを取り出す
    // sim.image_ptr() はメモリの先頭番地を返す整数
    const ptr = sim.image_ptr();

    // wasm.memory.buffer はRustとJSが共有している生のメモリ空間
    // そこから Uint8ClampedArray で「画像データ部分」だけを切り出す
    const cells = new Uint8ClampedArray(
      wasm.memory.buffer,
      ptr,
      width * height * 4
    );

    // C. 切り出したデータをImageDataにセットして描画
    imageData.data.set(cells);
    ctx.putImageData(imageData, 0, 0);

    requestAnimationFrame(render);
  }

  render();
}

run();
