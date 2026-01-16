import init, { FluidSimulation } from "fluid-sim";
import wasmUrl from "fluid-sim/fluid_sim_bg.wasm?url";

async function run() {
  const wasm = await init(wasmUrl);

  // シミュレーション解像度
  const SIM_SIZE = 128;
  const sim = FluidSimulation.new(SIM_SIZE);

  const canvas = document.getElementById("canvas");
  canvas.width = window.innerWidth;
  canvas.height = window.innerHeight;

  const ctx = canvas.getContext("2d");
  ctx.imageSmoothingEnabled = true;

  // オフスクリーンCanvas
  const bufferCanvas = document.createElement("canvas");
  bufferCanvas.width = SIM_SIZE;
  bufferCanvas.height = SIM_SIZE;
  const bufferCtx = bufferCanvas.getContext("2d");
  const bufferImageData = bufferCtx.createImageData(SIM_SIZE, SIM_SIZE);

  // --- マウス操作 ---
  let isMouseDown = false;
  let lastX = 0;
  let lastY = 0;

  canvas.addEventListener("mousedown", (e) => {
    isMouseDown = true;
    lastX = e.clientX;
    lastY = e.clientY;
  });
  canvas.addEventListener("mouseup", () => (isMouseDown = false));

  canvas.addEventListener("mousemove", (e) => {
    const rect = canvas.getBoundingClientRect();
    const x = Math.floor(((e.clientX - rect.left) / canvas.width) * SIM_SIZE);
    const y = Math.floor(((e.clientY - rect.top) / canvas.height) * SIM_SIZE);

    const velocityX = (e.clientX - lastX) * 1.5;
    const velocityY = (e.clientY - lastY) * 1.5;

    // インクと風を追加
    sim.add_density(x, y, 200.0);
    sim.add_velocity(x, y, velocityX, velocityY);

    lastX = e.clientX;
    lastY = e.clientY;
  });

  // ★修正箇所: ここで startTime を定義します！
  let startTime = Date.now();

  function render() {
    // Rustに時間を渡す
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

    // 1. 残像処理 (長く残るように0.02)
    ctx.globalCompositeOperation = "source-over";
    ctx.fillStyle = "rgba(0, 0, 0, 0.02)";
    ctx.fillRect(0, 0, canvas.width, canvas.height);

    // 2. 加算合成 + ぼかし
    ctx.globalCompositeOperation = "lighter";
    ctx.filter = "blur(20px)"; // ふわっとさせる

    const scale = 1.1;
    const w = canvas.width;
    const h = canvas.height;
    const offsetX = (w - w * scale) / 2;
    const offsetY = (h - h * scale) / 2;

    // メイン描画
    ctx.drawImage(bufferCanvas, 0, 0, w, h);

    // 3. RGBずらし風の重ねがけ
    ctx.filter = "blur(40px)";
    ctx.globalAlpha = 0.5;
    ctx.drawImage(bufferCanvas, offsetX, offsetY, w * scale, h * scale);

    // リセット
    ctx.globalAlpha = 1.0;
    ctx.filter = "none";

    requestAnimationFrame(render);
  }

  render();
}

run();
