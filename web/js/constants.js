export const HATS = [
  "No Hat", "Royal Crown", "Wizard Hat", "Golden Halo",
  "Top Hat", "Cozy Beanie", "Viking Crest", "Sprout Leaf",
  "Ribbon Bow", "Party Cone", "Headphones", "Star Crest",
  "Knight Crest", "Emerald Gem", "Sunburst", "Master Crown", "Champion Star"
];

export const DEMO_ITEMS = [
  { kind: "level", lvl: 1, title: "Demo 1: Colony Surge", desc: "Click & send jellies across pods" },
  { kind: "level", lvl: 2, title: "Demo 2: Neutral Pods", desc: "Capture grey nodes & drag-select" },
  { kind: "level", lvl: 3, title: "Demo 3: Spawner Tiers", desc: "Evolve Spawners to boost growth" },
  { kind: "level", lvl: 5, title: "Demo 4: Fort Turrets", desc: "Break past laser-firing Forts" },
  { kind: "level", lvl: 8, title: "Demo 5: Lab Weapons", desc: "Brew Freeze & cancel chemicals" },
  { kind: "level", lvl: 10, title: "Demo 6: Pod Morphing", desc: "Transform Pods into Spawner/Fort/Lab" },
  { kind: "sandbox", mode: 1, title: "Unit Lab Matrix", desc: "Inspect all unit classes, tiers & FX" },
  { kind: "sandbox", mode: 2, title: "Factions Arena Demo", desc: "All 6 jelly factions & Boss showcase" }
];

export const PLAYABLE_CHAPTERS = [
  {
    id: 0,
    title: "Easy (14)",
    biome: "Emerald Reef · Skirmish Battles 1–14",
    levels: [4, 6, 7, 9, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20]
  },
  {
    id: 1,
    title: "Normal (15)",
    biome: "Aqua Lagoon · Forts, Labs & Mazes 15–29",
    levels: [21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32, 33, 34, 35]
  },
  {
    id: 2,
    title: "Hard (15)",
    biome: "Deep Sanctum · Multi-Fronts & Red Boss",
    levels: [36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47, 48, 49, 50]
  },
  {
    id: 3,
    title: "Crazy (12)",
    biome: "Amber Cavern · Walls & Superweapons",
    levels: [51, 52, 53, 54, 55, 56, 57, 58, 59, 60, 61, 62]
  },
  {
    id: 4,
    title: "Insane (13)",
    biome: "Obsidian Abyss · 4-Way War & Final Boss",
    levels: [63, 64, 65, 66, 67, 68, 69, 70, 71, 72, 73, 74, 75]
  }
];

export const PLAYABLE_LEVELS = PLAYABLE_CHAPTERS.flatMap((c) => c.levels);
export const DEMO_LEVEL_SET = new Set([1, 2, 3, 5, 8, 10]);

export function playableNumberFor(internalLevel) {
  const idx = PLAYABLE_LEVELS.indexOf(internalLevel);
  return idx >= 0 ? idx + 1 : 0;
}

export const ACHS = [
  { id: "bonuses", name: "Bonus Hunter", desc: "Pick up 3 arena bonuses", max: 3 },
  { id: "barracks", name: "Spawner Builder", desc: "Create 30 Spawners", max: 30 },
  { id: "forts", name: "Fortress Maker", desc: "Create 5 Forts", max: 5 },
  { id: "labs", name: "Mad Scientist", desc: "Create 10 Labs", max: 10 },
  { id: "neutral", name: "Pioneer", desc: "Capture 70 neutral jellies", max: 70 },
  { id: "captured", name: "Conqueror", desc: "Capture 300 jellies total", max: 300 },
  { id: "freezes", name: "Cryo Master", desc: "Freeze 10 buildings", max: 10 },
  { id: "captures", name: "Lab Surge", desc: "Capture 20 buildings via Lab", max: 20 },
  { id: "infects", name: "Biohazard", desc: "Infect 15 buildings", max: 15 },
  { id: "produced", name: "Jelly Factory", desc: "Produce 30,000 jellies", max: 30000 },
  { id: "fort_kills", name: "Sharp Shooter", desc: "Shoot down 1,000 jellies", max: 1000 },
  { id: "upgrades", name: "Investor", desc: "Spend 5,000 jellies upgrading", max: 5000 },
  { id: "max_b", name: "Elite Economy", desc: "Hold 5 maxed Spawners in one level", max: 5 },
  { id: "max_f", name: "Iron Bastion", desc: "Hold 3 maxed Forts in one level", max: 3 },
  { id: "max_l", name: "Research Hub", desc: "Hold 2 maxed Labs in one level", max: 2 },
  { id: "lvl10", name: "Graduate", desc: "Complete Tutorial Demo 6", max: 1 },
  { id: "lvl45", name: "Boss Slayer", desc: "Defeat the Red Boss", max: 1 },
  { id: "lvl75", name: "Grand Champion", desc: "Defeat the Final Boss", max: 1 }
];

export const SAVE_KEY = "slime_surge_save_v2";
export const THUMB_W = 240;
export const THUMB_H = 150;
