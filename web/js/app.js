import { AudioManager } from "./audio.js";
import { renderLevelGrid } from "./levels.js";
import { openMetaModal, showResultModal } from "./modals.js";
import { loadSave, persistSave, syncAchievementsAfterMatch } from "./storage.js";

(async function () {
  const save = loadSave();
  const audio = new AudioManager(save);

  const resp = await fetch("./slime_surge.wasm?v=" + Date.now());
  const bytes = await resp.arrayBuffer();
  const { instance } = await WebAssembly.instantiate(bytes, {});
  const api = instance.exports;
  const W = api.wasm_width();
  const H = api.wasm_height();
  api.wasm_init();
  api.wasm_set_hat(save.hat);

  const screens = {
    menu: document.getElementById("screen-menu"),
    levels: document.getElementById("screen-levels"),
    game: document.getElementById("screen-game")
  };

  let activeView = "menu";
  let currentChapter = Math.min(4, Math.floor((Math.max(1, save.unlocked) - 1) / 15));
  let isLabMode = false;
  let paused = false;
  let speedIdx = 0;
  const speeds = [1.0, 2.0, 0.5];
  let outcomeShown = 0;
  let labFocus = -1;
  let labFac = 0;
  let labLvl = 1;

  function syncChapterTabUi() {
    document.querySelectorAll("#chapter-tabs button").forEach((b) => {
      b.classList.toggle("active", Number(b.dataset.ch) === currentChapter);
    });
  }

  function showScreen(name) {
    activeView = name;
    Object.entries(screens).forEach(([k, el]) => el.classList.toggle("active", k === name));
    if (name === "levels") {
      syncChapterTabUi();
      renderLevelGrid({
        save,
        api,
        currentChapter,
        audio,
        onLaunchLevel: launchLevel
      });
    }
  }

  function launchLevel(n) {
    isLabMode = false;
    paused = false;
    outcomeShown = 0;
    document.getElementById("modal-result").classList.remove("open");
    document.getElementById("lab-bar").classList.remove("visible");
    document.getElementById("game-corner-bar").classList.remove("lab-top");
    document.getElementById("g-pause").innerHTML = "&#10074;&#10074;";
    api.wasm_set_paused(0);
    api.wasm_set_hat(save.hat);
    api.wasm_load_level(n);
    showScreen("game");
  }

  function refreshLabButtons() {
    document.querySelectorAll("[data-lab-focus]").forEach((b) => {
      b.classList.toggle("active", Number(b.dataset.labFocus) === labFocus);
    });
    document.querySelectorAll("[data-lab-fac]").forEach((b) => {
      b.classList.toggle("active", Number(b.dataset.labFac) === labFac);
    });
    const tierBtn = document.querySelector("[data-lab-lvl]");
    if (tierBtn) tierBtn.textContent = `Tier L${labLvl}`;
  }

  // Main Menu & Level Select Controls
  document.getElementById("btn-play").addEventListener("click", () => {
    audio.ensureContext();
    audio.playUiClick();
    showScreen("levels");
  });
  document.getElementById("btn-ls-back").addEventListener("click", () => {
    audio.playUiClick();
    showScreen("menu");
  });
  document.getElementById("btn-wardrobe").addEventListener("click", () => {
    audio.ensureContext();
    audio.playUiClick();
    openMetaModal(save, api, audio);
  });
  document.getElementById("btn-ls-hats").addEventListener("click", () => {
    audio.playUiClick();
    openMetaModal(save, api, audio);
  });
  document.getElementById("meta-close").addEventListener("click", () => {
    audio.playUiClick();
    document.getElementById("modal-meta").classList.remove("open");
  });
  document.getElementById("btn-unlock-all").addEventListener("click", () => {
    audio.playUiClick();
    save.unlockAll = !save.unlockAll;
    persistSave(save);
    renderLevelGrid({ save, api, currentChapter, audio, onLaunchLevel: launchLevel });
  });

  const btnSound = document.getElementById("btn-sound");
  const btnMusic = document.getElementById("btn-music");
  btnSound.textContent = `Sound: ${save.sound ? "On" : "Off"}`;
  btnSound.classList.toggle("on", save.sound);
  btnMusic.textContent = `Music: ${save.music ? "On" : "Off"}`;
  btnMusic.classList.toggle("on", save.music);

  btnSound.addEventListener("click", () => {
    save.sound = !save.sound;
    btnSound.textContent = `Sound: ${save.sound ? "On" : "Off"}`;
    btnSound.classList.toggle("on", save.sound);
    persistSave(save);
    if (save.sound) {
      audio.ensureContext();
      audio.playUiClick();
    }
  });

  btnMusic.addEventListener("click", () => {
    save.music = !save.music;
    btnMusic.textContent = `Music: ${save.music ? "On" : "Off"}`;
    btnMusic.classList.toggle("on", save.music);
    persistSave(save);
    audio.ensureContext();
    audio.playUiClick();
    audio.updateMusicLoop();
  });

  document.getElementById("btn-unit-lab").addEventListener("click", () => {
    audio.ensureContext();
    audio.playUiClick();
    isLabMode = true;
    paused = false;
    api.wasm_set_paused(0);
    api.wasm_set_mode(1);
    document.getElementById("lab-bar").classList.add("visible");
    document.getElementById("game-corner-bar").classList.add("lab-top");
    refreshLabButtons();
    showScreen("game");
  });

  document.querySelectorAll("#chapter-tabs button").forEach((btn) => {
    btn.addEventListener("click", () => {
      audio.playUiClick();
      currentChapter = Number(btn.dataset.ch);
      syncChapterTabUi();
      renderLevelGrid({ save, api, currentChapter, audio, onLaunchLevel: launchLevel });
    });
  });

  document.querySelectorAll("[data-lab-focus]").forEach((b) =>
    b.addEventListener("click", () => {
      audio.playUiClick();
      labFocus = Number(b.dataset.labFocus);
      api.wasm_set_unit_focus(labFocus);
      refreshLabButtons();
    })
  );
  document.querySelectorAll("[data-lab-fac]").forEach((b) =>
    b.addEventListener("click", () => {
      audio.playUiClick();
      labFac = Number(b.dataset.labFac);
      api.wasm_set_tester_faction(labFac);
      refreshLabButtons();
    })
  );
  document.querySelector("[data-lab-lvl]").addEventListener("click", () => {
    audio.playUiClick();
    labLvl = (labLvl + 1) % 5;
    api.wasm_set_tester_level(labLvl);
    refreshLabButtons();
  });
  document.querySelectorAll("[data-lab-anim]").forEach((b) =>
    b.addEventListener("click", () => {
      audio.playUiClick();
      api.wasm_trigger_anim(Number(b.dataset.labAnim));
    })
  );

  // In-Game Corner Controls
  document.getElementById("g-all").addEventListener("click", () => {
    audio.playUiClick();
    api.wasm_select_all_spawners();
  });
  document.getElementById("g-pause").addEventListener("click", (e) => {
    audio.playUiClick();
    paused = !paused;
    api.wasm_set_paused(paused ? 1 : 0);
    e.currentTarget.innerHTML = paused ? "&#9654;" : "&#10074;&#10074;";
  });
  document.getElementById("g-speed").addEventListener("click", (e) => {
    audio.playUiClick();
    speedIdx = (speedIdx + 1) % speeds.length;
    api.wasm_set_speed(speeds[speedIdx]);
    e.currentTarget.textContent = speeds[speedIdx] + "x";
  });
  document.getElementById("g-restart").addEventListener("click", () => {
    audio.playUiClick();
    if (isLabMode) api.wasm_set_mode(1);
    else launchLevel(api.wasm_current_level());
  });
  document.getElementById("g-levels").addEventListener("click", () => {
    audio.playUiClick();
    document.getElementById("modal-result").classList.remove("open");
    showScreen("levels");
  });
  document.getElementById("g-guide").addEventListener("click", () => {
    audio.playUiClick();
    api.wasm_set_paused(1);
    document.getElementById("modal-guide").classList.add("open");
  });
  document.getElementById("guide-close").addEventListener("click", () => {
    audio.playUiClick();
    document.getElementById("modal-guide").classList.remove("open");
    if (!paused) api.wasm_set_paused(0);
  });

  // Result Modal Controls
  document.getElementById("res-next").addEventListener("click", () => {
    audio.playUiClick();
    const cur = api.wasm_current_level();
    if (cur < 75) launchLevel(cur + 1);
    else showScreen("levels");
  });
  document.getElementById("res-retry").addEventListener("click", () => {
    audio.playUiClick();
    launchLevel(api.wasm_current_level());
  });
  document.getElementById("res-levels").addEventListener("click", () => {
    audio.playUiClick();
    document.getElementById("modal-result").classList.remove("open");
    showScreen("levels");
  });
  document.getElementById("res-skip").addEventListener("click", () => {
    const cur = api.wasm_current_level();
    if (cur !== 45 && cur !== 75 && save.skipsLeft > 0) {
      audio.playUiClick();
      save.skipsLeft--;
      save.skipped[cur] = true;
      save.unlocked = Math.max(save.unlocked, Math.min(75, cur + 1));
      persistSave(save);
      if (cur < 75) launchLevel(cur + 1);
    }
  });

  // Canvas Rendering & Input
  const canvas = document.getElementById("game-canvas");
  const ctx = canvas.getContext("2d", { alpha: false });
  const frameImageData = ctx.createImageData(W, H);

  function toCanvasCoords(ev) {
    const rect = canvas.getBoundingClientRect();
    return [
      ((ev.clientX - rect.left) / rect.width) * W,
      ((ev.clientY - rect.top) / rect.height) * H
    ];
  }

  canvas.addEventListener("pointermove", (ev) => {
    const [x, y] = toCanvasCoords(ev);
    api.wasm_pointer_move(x, y);
  });
  canvas.addEventListener("pointerdown", (ev) => {
    audio.ensureContext();
    const [x, y] = toCanvasCoords(ev);
    api.wasm_set_shift(ev.shiftKey ? 1 : 0);
    api.wasm_pointer_down(x, y);
  });
  canvas.addEventListener("pointerup", (ev) => {
    const [x, y] = toCanvasCoords(ev);
    api.wasm_set_shift(ev.shiftKey ? 1 : 0);
    api.wasm_pointer_up(x, y);
  });

  window.addEventListener("keydown", (ev) => {
    if (ev.key === "Shift") api.wasm_set_shift(1);
    if (activeView !== "game") return;
    if (ev.code === "Space") {
      ev.preventDefault();
      api.wasm_select_all_spawners();
    }
    if (ev.key === "p" || ev.key === "P") document.getElementById("g-pause").click();
    if (ev.key === "r" || ev.key === "R") document.getElementById("g-restart").click();
  });
  window.addEventListener("keyup", (ev) => {
    if (ev.key === "Shift") api.wasm_set_shift(0);
  });

  let lastTs = performance.now();
  function frame(ts) {
    const dt = Math.min(50, Math.max(0, ts - lastTs));
    lastTs = ts;

    if (activeView === "game") {
      api.wasm_tick(dt);
      audio.handleSoundEvents(api.wasm_pop_sound_events());
      const ptr = api.wasm_render();
      frameImageData.data.set(new Uint8ClampedArray(api.memory.buffer, ptr, W * H * 4));
      ctx.putImageData(frameImageData, 0, 0);

      if (!isLabMode && outcomeShown === 0) {
        const out = api.wasm_outcome();
        if (out === 1 || out === 2) {
          outcomeShown = out;
          const lvl = api.wasm_current_level();
          const score = api.wasm_score();
          const stars = api.wasm_stars();
          syncAchievementsAfterMatch(save, api, out === 1, lvl);
          if (out === 1) {
            save.stars[lvl] = Math.max(save.stars[lvl] || 0, stars);
            save.scores[lvl] = Math.max(save.scores[lvl] || 0, score);
            save.unlocked = Math.max(save.unlocked, Math.min(75, lvl + 1));
            persistSave(save);
          }
          showResultModal({
            won: out === 1,
            lvl,
            score,
            stars,
            timeS: api.wasm_time_s(),
            save,
            audio
          });
        }
      }
    }
    requestAnimationFrame(frame);
  }
  requestAnimationFrame(frame);
})();
