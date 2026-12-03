import { ACHS, DEMO_ITEMS, DEMO_LEVEL_SET, HATS, PLAYABLE_LEVELS, playableNumberFor } from "./constants.js";
import { persistSave } from "./storage.js";

export function openMetaModal(save, api, audio) {
  const unlockedCount = ACHS.filter((a) => (save.totals[a.id] || 0) >= a.max).length + 2;
  const hg = document.getElementById("hat-grid");
  hg.innerHTML = "";
  HATS.forEach((nm, idx) => {
    const unlocked = idx <= unlockedCount || save.unlockAll;
    const tile = document.createElement("div");
    tile.className = "item-tile" + (save.hat === idx ? " equipped" : unlocked ? " unlocked" : "");
    tile.style.cursor = unlocked ? "pointer" : "default";
    const sub = save.hat === idx
      ? "Equipped"
      : unlocked
        ? "Click to wear"
        : `Unlock ${Math.max(1, idx - 2)} badge(s)`;
    tile.innerHTML = `<strong>${nm}</strong><br><span class="tile-sub">${sub}</span>`;
    if (unlocked) {
      tile.addEventListener("click", () => {
        audio.playUiClick();
        save.hat = idx;
        api.wasm_set_hat(idx);
        persistSave(save);
        openMetaModal(save, api, audio);
      });
    }
    hg.appendChild(tile);
  });

  const ag = document.getElementById("ach-grid");
  ag.innerHTML = "";
  ACHS.forEach((a) => {
    const val = Math.min(a.max, save.totals[a.id] || 0);
    const done = val >= a.max;
    const tile = document.createElement("div");
    tile.className = "item-tile" + (done ? " unlocked" : "");
    tile.innerHTML = `<strong>${a.name}</strong> (${val}/${a.max})<br><span class="tile-sub">${a.desc}</span>`;
    ag.appendChild(tile);
  });
  document.getElementById("modal-meta").classList.add("open");
}

export function showResultModal({ won, lvl, score, stars, timeS, save, audio }) {
  const titleEl = document.getElementById("res-title");
  const starsEl = document.getElementById("res-stars");
  const infoEl = document.getElementById("res-info");
  const nextBtn = document.getElementById("res-next");
  const skipBtn = document.getElementById("res-skip");

  const isDemo = DEMO_LEVEL_SET.has(lvl);
  const demoLevels = DEMO_ITEMS.filter((d) => d.kind === "level").map((d) => d.lvl);
  const label = isDemo ? `Demo Lesson ${demoLevels.indexOf(lvl) + 1}` : `Battle #${playableNumberFor(lvl)}`;

  if (won) {
    titleEl.textContent = `${label} Complete!`;
    starsEl.innerHTML = [1, 2, 3]
      .map(
        (s, idx) =>
          `<span class="pop-star ${s <= stars ? "star-on" : "star-off"}" style="animation-delay:${idx * 90}ms">&#9733;</span>`
      )
      .join("");
    infoEl.textContent = `Score: ${score}  ·  Best: ${save.scores[lvl]}  ·  Time: ${timeS.toFixed(1)}s`;
    if (isDemo) {
      const hasNextDemo = demoLevels.indexOf(lvl) < demoLevels.length - 1;
      nextBtn.textContent = hasNextDemo ? "Next Demo" : "Start Campaign";
      nextBtn.style.display = "";
    } else {
      const hasNextBattle = playableNumberFor(lvl) < PLAYABLE_LEVELS.length;
      nextBtn.textContent = "Next Battle";
      nextBtn.style.display = hasNextBattle ? "" : "none";
    }
    skipBtn.style.display = "none";
    if (stars === 3) {
      setTimeout(() => audio.playJingle(), 280);
    }
  } else {
    titleEl.textContent = `${label} Defeated`;
    starsEl.innerHTML = `<span class="star-off">&#9733;&#9733;&#9733;</span>`;
    infoEl.textContent = "Try expanding toward Neutral pods faster or upgrading early!";
    nextBtn.style.display = "none";
    skipBtn.style.display =
      !isDemo && lvl !== 45 && lvl !== 75 && save.skipsLeft > 0 ? "" : "none";
  }

  document.getElementById("modal-result").classList.add("open");
}
