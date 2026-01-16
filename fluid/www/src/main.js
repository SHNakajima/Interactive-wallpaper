import init, { FluidSimulation } from "fluid-sim";
import wasmUrl from "fluid-sim/fluid_sim_bg.wasm?url";

async function run() {
  const wasm = await init(wasmUrl);

  // シミュレーション解像度（128〜256くらいが動作軽快）
  // 画面解像度と同じにすると重すぎるので、小さく計算して大きく表示します
  const SIM_SIZE = 128;
  const sim = FluidSimulation.new(SIM_SIZE);

  const canvas = document.getElementById("canvas");
  // 表示サイズはウィンドウいっぱい
  canvas.width = window.innerWidth;
  canvas.height = window.innerHeight;

  // ★重要：小さな計算結果を拡大して表示する設定
  // これをしないとぼやけずにカクカクしてしまいます
  const ctx = canvas.getContext("2d");
  ctx.imageSmoothingEnabled = true;

  // オフスクリーンCanvas（計算サイズのバッファ）を作る
  const bufferCanvas = document.createElement("canvas");
  bufferCanvas.width = SIM_SIZE;
  bufferCanvas.height = SIM_SIZE;
  const bufferCtx = bufferCanvas.getContext("2d");
  const bufferImageData = bufferCtx.createImageData(SIM_SIZE, SIM_SIZE);

  // --- マウス操作の処理 ---
  let isMouseDown = false;
  let lastX = 0;
  let lastY = 0;

  canvas.addEventListener("mousedown", (e) => {
    isMouseDown = true;
    lastX = e.clientX;
    lastY = e.clientY;
  });
  canvas.addEventListener("mouseup", () => (isMouseDown = false));

  // マウスが動いたらインクと風を追加
  canvas.addEventListener("mousemove", (e) => {
    // 座標変換: 画面座標 -> シミュレーション座標(0~128)
    const rect = canvas.getBoundingClientRect();
    const x = Math.floor(((e.clientX - rect.left) / canvas.width) * SIM_SIZE);
    const y = Math.floor(((e.clientY - rect.top) / canvas.height) * SIM_SIZE);

    // マウスの速度を計算
    const velocityX = (e.clientX - lastX) * 1.5; // 少し強めに
    const velocityY = (e.clientY - lastY) * 1.5;

    // Rustの関数を呼ぶ！
    // インクをドバっと追加
    sim.add_density(x, y, 200.0);
    // マウスの動きに合わせて風を起こす
    sim.add_velocity(x, y, velocityX, velocityY);

    lastX = e.clientX;
    lastY = e.clientY;
  });

  function render() {
    // 1. 計算
    sim.update();

    // 2. メモリから取り出し
    const ptr = sim.image_ptr();
    const cells = new Uint8ClampedArray(
      wasm.memory.buffer,
      ptr,
      SIM_SIZE * SIM_SIZE * 4
    );

    // 3. オフスクリーンCanvasに描画
    bufferImageData.data.set(cells);
    bufferCtx.putImageData(bufferImageData, 0, 0);

    // 4. メインCanvasに拡大描画（黒背景の上に描く）
    ctx.fillStyle = "black";
    ctx.fillRect(0, 0, canvas.width, canvas.height);

    // drawImageで拡大すると、imageSmoothingEnabled=trueのおかげで綺麗にボケます
    ctx.drawImage(bufferCanvas, 0, 0, canvas.width, canvas.height);

    requestAnimationFrame(render);
  }

  render();
}

run();
