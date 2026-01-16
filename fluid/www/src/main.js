import init, { FluidSimulation } from "fluid-sim";
import wasmUrl from "fluid-sim/fluid_sim_bg.wasm?url";

async function run() {
  const wasm = await init(wasmUrl);

  // ★修正1: 解像度を大幅アップ (128 -> 256)
  // これでカクカク感が物理的に減ります
  const SIM_SIZE = 256;
  const sim = FluidSimulation.new(SIM_SIZE);

  const canvas = document.getElementById("canvas");
  canvas.width = window.innerWidth;
  canvas.height = window.innerHeight;

  const ctx = canvas.getContext("2d");
  // 滑らか補間を有効化
  ctx.imageSmoothingEnabled = true;
  ctx.imageSmoothingQuality = "high";

  const bufferCanvas = document.createElement("canvas");
  bufferCanvas.width = SIM_SIZE;
  bufferCanvas.height = SIM_SIZE;
  const bufferCtx = bufferCanvas.getContext("2d");
  const bufferImageData = bufferCtx.createImageData(SIM_SIZE, SIM_SIZE);

  // --- マウス操作 ---
  const getPos = (e) => (e.touches ? e.touches[0] : e);
  let isMouseDown = false;
  let lastX = 0;
  let lastY = 0;

  const start = (e) => {
    isMouseDown = true;
    const pos = getPos(e);
    lastX = pos.clientX;
    lastY = pos.clientY;
  };
  const end = () => {
    isMouseDown = false;
  };
  const move = (e) => {
    const pos = getPos(e);
    const rect = canvas.getBoundingClientRect();
    // 座標計算の精度確保
    const x = Math.floor(((pos.clientX - rect.left) / canvas.width) * SIM_SIZE);
    const y = Math.floor(((pos.clientY - rect.top) / canvas.height) * SIM_SIZE);

    const velocityX = (pos.clientX - lastX) * 2.5;
    const velocityY = (pos.clientY - lastY) * 2.5;

    // 解像度が上がったので、投入するインク量も増やさないと薄くなります
    sim.add_density(x, y, 500.0);
    sim.add_velocity(x, y, velocityX, velocityY);

    lastX = pos.clientX;
    lastY = pos.clientY;
  };

  canvas.addEventListener("mousedown", start);
  canvas.addEventListener("touchstart", start);
  canvas.addEventListener("mouseup", end);
  canvas.addEventListener("touchend", end);
  canvas.addEventListener("mousemove", move);
  canvas.addEventListener("touchmove", move);

  let startTime = Date.now();

  function render() {
    const time = (Date.now() - startTime) / 1000;
    sim.update(time);

    const ptr = sim.image_ptr();
    const cells = new Uint8ClampedArray(
      wasm.memory.buffer,
      ptr,
      SIM_SIZE * SIM_SIZE * 4
    );

    bufferImageData.data.set(cells);
    bufferCtx.putImageData(bufferImageData, 0, 0);

    // --- 描画パイプライン ---

    // ★修正2: 残像を強力に消す
    // Alphaを 0.1 -> 0.2 に上げます。これで「画面焼け」を防ぎます。
    ctx.globalCompositeOperation = "source-over";
    ctx.fillStyle = "rgba(0, 0, 0, 0.2)";
    ctx.fillRect(0, 0, canvas.width, canvas.height);

    // ★修正3: 描画モードとぼかしの最適化
    ctx.globalCompositeOperation = "lighter"; // 加算合成で光らせる

    // 256x256あれば、ぼかしは 10px 程度で十分綺麗になります
    // ぼかしすぎると色が薄くなるので注意
    ctx.filter = "blur(12px)";

    const w = canvas.width;
    const h = canvas.height;

    // メイン描画
    // バッファを画面いっぱいに引き伸ばして描画
    ctx.drawImage(bufferCanvas, 0, 0, w, h);

    // おまけ：中心部を少し白く光らせるための重ねがけ（弱め）
    ctx.globalCompositeOperation = "source-over"; // ここは通常合成で重ねる
    ctx.globalAlpha = 0.3; // 薄く
    ctx.filter = "blur(4px)"; // くっきりと
    ctx.drawImage(bufferCanvas, 0, 0, w, h);

    // リセット
    ctx.globalAlpha = 1.0;
    ctx.filter = "none";

    requestAnimationFrame(render);
  }

  render();
}

run();
