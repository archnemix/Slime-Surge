import { SAVE_KEY } from "./constants.js";

const DEFAULT_TOTALS = {
  bonuses: 0, barracks: 0, forts: 0, labs: 0,
  neutral: 0, captured: 0, freezes: 0, captures: 0,
  infects: 0, produced: 0, fort_kills: 0, upgrades: 0,
  max_b: 0, max_f: 0, max_l: 0, lvl10: 0, lvl45: 0, lvl75: 0
};

export function loadSave() {
  const base = {
    unlockedPlayable: 1,
    unlockAll: false,
    skipsLeft: 5,
    stars: {},
    scores: {},
    skipped: {},
    hat: 0,
    sound: true,
    music: false,
    totals: { ...DEFAULT_TOTALS }
  };
  try {
    const raw = localStorage.getItem(SAVE_KEY);
    if (!raw) return base;
    const parsed = JSON.parse(raw);
    return {
      ...base,
      ...parsed,
      totals: { ...DEFAULT_TOTALS, ...(parsed.totals || {}) }
    };
  } catch (_) {
    return base;
  }
}

export function persistSave(save) {
  try {
    localStorage.setItem(SAVE_KEY, JSON.stringify(save));
  } catch (_) {}
}

export function syncAchievementsAfterMatch(save, api, won, lvl) {
  const cur = {
    bonuses: api.wasm_stat_bonuses_picked(),
    barracks: api.wasm_stat_created_barracks(),
    forts: api.wasm_stat_created_forts(),
    labs: api.wasm_stat_created_labs(),
    neutral: api.wasm_stat_captured_neutral(),
    captured: api.wasm_stat_captured_total(),
    freezes: api.wasm_stat_lab_freezes(),
    captures: api.wasm_stat_lab_captures(),
    infects: api.wasm_stat_lab_infects(),
    produced: api.wasm_stat_jellies_produced(),
    fort_kills: api.wasm_stat_killed_fort(),
    upgrades: api.wasm_stat_upgrades_cost()
  };
  for (const k of Object.keys(cur)) {
    save.totals[k] = (save.totals[k] || 0) + cur[k];
  }
  save.totals.max_b = Math.max(save.totals.max_b || 0, api.wasm_maxed_barracks());
  save.totals.max_f = Math.max(save.totals.max_f || 0, api.wasm_maxed_forts());
  save.totals.max_l = Math.max(save.totals.max_l || 0, api.wasm_maxed_labs());
  if (won) {
    if (lvl >= 10) save.totals.lvl10 = 1;
    if (lvl === 45) save.totals.lvl45 = 1;
    if (lvl === 75) save.totals.lvl75 = 1;
  }
  persistSave(save);
}
