# Changelog — Banana Calc 🍌

All the delightful nonsense, versioned.

## v24.0.0 — "Peely's Playground" (2026-12-29)
- 🃏 **New mini-game: Peel-jack** — a fresh 🃏 **Peel-jack** tab in the ✨ hub: blackjack against the house, banana edition. Bet 5, 10, or 25 coins per hand; win pays 2×, a natural 🍌 blackjack pays 2.5×, pushes refund. The dealer stands on all 17s; double down takes exactly one card and auto-stands. The shoe is seeded and auto-reshuffles when it runs low, and session stats (games, wins, blackjacks, streaks) persist. Win streaks pay a **+8 coin** bonus when you beat your personal best. Pure logic in `blackjack.rs` (19 tests — hand scoring with soft aces, blackjack/push/bust settlements, double, dealer draw, reshuffle, seeded shoe), tab wiring + payouts in `v24hub.rs`.
- 🖼️ **Table Gallery** — a fresh 🖼️ **Gallery** hub tab: seven pinball table skins you can buy and equip — 🌑 Midnight (60 coins), 📜 Paper Peel (120), 🌴 Neon Jungle (120) — plus **weather unlocks**: go outside in the sun and 🌞 Sunburst, in snow and ❄️ Frosty, in the rain and 🌧️ Monsoon appear in your gallery for free (checked live against the app's weather feed, once each). The equipped skin repaints the whole pinball table — felt, walls, bumpers, slings, flippers, ball. Pure palette + unlock logic in `skins.rs` (6 tests), gallery UI in `v24hub.rs`.
- 🐒 **Peely's Den** — a fresh 🐒 **Den** hub tab: your pet grows up. Four evolution stages (Baby Peely → Peely → Cool Peely → Golden Peely) driven by ripeness, three ripeness-gated tricks (Juggle 🍌, Backflip 🤸, Encore 🎤), and every game you finish — pinball, snake, mines, breakout, Peel-jack, or the daily puzzle — gives Peely a **care boost** (happiness + ripeness). Feed him from the Den or the palette.
- 🔍 **Command palette** — press **Ctrl/Cmd+K** (or the 🔍 button in the hub) to open a fuzzy search over every hub tab plus actions (Feed Peely, mute/unmute). Type to filter, click or Esc to close. Hub-embedded panel, so it plays nice with screenshots. Pure matching in `palette.rs` (2 tests), panel + keybinding wired in `ui.rs`/`app.rs`.
- 💾 Save-safe: blackjack session, equipped skin, and owned skins persist via `serde(default)` with a load guard (resize + always own Classic); old saves stay valid. New demo hooks: `blackjack`, `gallery`, `den`, `palette`.
- 🧪 628 tests green (31 new: 19 blackjack, 6 skins, 2 palette, 3 pet stage/trick/care, 1 economy balance).

## v23.0.0 — "Pinball Night" (2026-12-23)
- 🕹️ **New mini-game: Banana Pinball** — a fresh 🕹️ **Pinball** tab in the ✨ hub, and the hub's first *table*: a 160×240 field with gravity, three 🍌 bumpers (25 pts each), two slingshot bands (10 pts), and three jackpot rollover lanes at the top — light all three ⭐ and the table pays a 500-point jackpot. Two flipper-controlled bananas at the bottom, 3 balls per game, and a plunger that fires a seeded launch. Hold ◀ ▶ (or A/D, or the on-screen buttons) to flip; space or a tap on the table launches. Finishing a game pays **+12 coins**, every jackpot adds **+6**, a new best adds **+10**. Pure logic in `pinball.rs` (12 tests — seeded launches, wall/bumper/sling/flipper collisions, lane re-light cooldowns, drain handling), rendering + tick wiring in `v23hub.rs`.
- 🐍 **Peel Snake goes public** — the hidden S-N-A-K-E keypad easter egg gets a proper 🐍 **Snake** hub tab: same 9×9 garden, same speed-ramp (the snake gets faster the more bananas you eat), now with a D-pad, restart/quit buttons, and persistent stats (games + best score). Hub-run finishes pay **+6 coins**, each banana adds **+1** (capped at 12), a new best adds **+8**. The original easter-egg window still works exactly as before — keypad runs just don't touch hub stats. Pure logic in `snake.rs` (17 tests incl. new seeded RNG + speed ramp + stats banking), tab wiring in `v23hub.rs`.
- 🎨 **Coin-shop themes** — the theme shop grows two coin-purchasable palettes: 🌴 **Neon Jungle** (150 coins) and 📜 **Paper Peel** (100 coins). Buy once, equip forever — shop themes live at reserved indices 100+ so they can never collide with achievement themes or your custom ones. Owned shop themes show as equip buttons; locked ones show their price and how many more coins you need. Save-safe: `shop_themes` persists with `serde(default)` + a load guard that drops ownership you don't have.
- 🧪 597 tests green (31 new: 12 pinball, 17 snake, plus economy balance checks).

## v22.0.0 — "Arcade Night" (2026-12-23)
- 🧨 **New mini-game: Banana Minesweeper** — a fresh 🧨 **Mines** tab in the ✨ hub. A 9×9 field hides 10 peel mines; your first click is always safe, empty cells flood-open, and numbers tell you how many mines touch each square. Right-click (or flip on 🚩 flag mode) to plant flags. Clear the whole field to win **+15 coins**, and beat your fewest-moves record for **+8 more**. Seeded fields, full stats (games, wins, best moves) persist. Pure logic in `mines.rs` (13 tests), rendering + payout in `v22hub.rs`.
- 🧱 **New mini-game: Banana Breakout** — a fresh 🧱 **Breakout** tab, and the hub's first *physics* game: the hub ticks a real simulation while you steer. A 200×150 field, a 10×5 wall of bricks (top rows pay more), 3 lives, and a ball that picks up speed as it chews through the wall. Drag inside the field (or use ◀ ▶) to steer the paddle; tap to launch. Clear the wall for **+20 coins**, set a new best score for **+10 more**. Pure logic in `breakout.rs` (17 tests — seeded walls, bounce math, lives, win payouts), rendering + tick wiring in `v22hub.rs`.
- 🪙 **Economy pass** — v22 payout constants centralized in `economy.rs` (`MINES_WIN_COINS`, `MINES_NEW_BEST_COINS`, `BREAKOUT_WIN_COINS`, `BREAKOUT_NEW_BEST_COINS`) with a balance test keeping both games' payouts modest next to the daily ceiling.
- 💾 Save-safe: mines field + stats and breakout stats persist via `serde(default)` with atomic writes + backups, so old saves stay valid. New demo hooks: `mines`, `breakout`. Hub tab bar compacted a touch to keep all 32 tabs reachable.
- 🧪 579 tests green (31 new).

## v21.0.0 — "Game Night" (2026-12-23)
- 🎱 **New mini-game: Banana Bingo** — a fresh 🎱 **Bingo** tab in the ✨ hub. Classic 5×5 bingo with B-I-N-G-O number ranges (1–75) and a 🍌 free banana in the middle. Every card is dealt deterministically from a seed — the tab opens on the **daily card** derived from today's date — and you draw numbered balls from a shuffled bag. Each completed row, column, or diagonal is a **line** and pays **+4 coins**; mark all 25 squares for a **blackout** and an extra **+25 coins** lands. Lifetime stats (cards played, best lines, blackouts, lifetime lines) survive new cards. Pure logic in `bingo.rs` (14 tests), rendering + payout in `v21hub.rs`.
- 🧩 **New mini-game: Banana Match-3** — a fresh 🧩 **Match3** tab. An 8×8 board of six fruits: tap two adjacent fruits to swap them; a swap that lines up 3+ clears them, everything above collapses, and fresh fruit rains in — **cascades** chain with a rising combo multiplier (×1, ×2, ×3…). Runs of 4 forge a **stripe** (clears a whole row or column when caught in a clear), runs of 5+ forge a **bomb** (3×3 blast), and stripes caught in blasts detonate in a chain. Games are **20 moves**; a new personal best pays **+8 coins**. Boards are seeded and always start match-free with at least one legal move. Pure logic in `match3.rs` (16 tests), rendering + payout in `v21hub.rs`.
- 🪙 **Economy pass** — v21 payout constants centralized in `economy.rs` (`BINGO_LINE_COINS`, `BINGO_BLACKOUT_COINS`, `MATCH3_NEW_BEST_COINS`) with a new balance test: a perfect 12-line blackout card still stays under the daily-board ceiling.
- 💾 Save-safe: bingo card + bag and match-3 board + stats persist via `serde(default)` with atomic writes + backups, so old saves stay valid. New demo hooks: `bingo`, `match3`.
- 🧪 548 tests green (31 new).

## v20.0.0 — "Rise and Peel" (2026-12-23)
- 📅 **Daily Banana Challenge** — a fresh 📅 **Daily** tab in the ✨ hub. Every day, three challenges are drawn deterministically from the date (do 25 calcs, peel 6 bananas, land a stack run of 8, win 2 memory matches, cash 6 casino wins…), each with a small/medium/big goal tier. Progress counts automatically as you use the app — including your casino wins today, measured against a day-start baseline. Claim each finished challenge for coins + XP; claim on consecutive days and your **streak** grows, paying +2 extra coins per day (capped at +20). Boards roll over cleanly at midnight; missed days break the streak. Pure logic in `challenge.rs` (11 tests), UI in `v20hub.rs`.
- ⚡ **New mini-game: Banana Blitz** — a fresh ⚡ **Blitz** tab. A 30-second math sprint: questions ramp from single digits to 4-digit division as the clock runs down, and you answer on the tab's own 3×4 pad (⌫ and ✓ included). Streaks multiply your score (+2 per consecutive correct), wrong answers cost 2 seconds and break the streak. Beat your personal best and it pays **+6 coins**; every run counts. Pure logic in `blitz.rs` (14 tests), rendering + payout in `v20hub.rs`.
- 🪙 **Economy pass** — v20 reward constants centralized in `economy.rs` (`BLITZ_NEW_BEST_COINS`), with balance tests: a full day of challenges stays under a sane ceiling, and the Blitz bonus stays modest next to it. Challenge coin/XP tiers live with their kinds.
- 💾 Save-safe: challenge board + Blitz stats persist via `serde(default)` with atomic writes + backups, so old saves stay valid. New demo hooks: `board`, `blitz`.
- 🧪 517 tests green (27 new).

## v19.0.2 — "The Quiet Peel" (2026-12-23)
- 🧹 **Cleanup** — removed the unused `Talkback::on_error` method and its unused line pool. The build no longer warns that the method is never used; the app only ever roasts divide-by-zero (via `on_div_zero`), so those generic error lines were never spoken. No behavior change.
- 🧪 490 tests green.

## v19.0.1 — "Hello, GitHub" (2026-12-23)
- First version kept in Git, with a release script. Source for versions before 19 wasn't kept, so their history is only in this file.
- 🌦️ The weather location is no longer built in. Set it in `~/.config/banana-calc/location.json` (see the README); without that file it shows New York.
- 🧪 490 tests (2 new).

## v19.0.0 — "The Polished Peely" (2026-12-23)
- 🔍 **Contrast pass** — the scientific keypad's function keys (MC/MR, sin/cos/tan, ln/log…) were yellow text on a yellow fill: unreadable on every theme. They now use the theme's dark operator text, and **both keypads got a stronger outline** so keys pop off the panel. Fixed everywhere, including Serious Mode.
- 🌓 **High-Contrast mode** — new toggle in ⚙️ Settings → Interface. When on, every theme's text colors are pushed to black/white until each fill/text pair clears a WCAG-style contrast ratio (keys ≥ 4.5:1, dim text ≥ 3.0:1). Pure, unit-tested color math (`contrast.rs`) — works on all five shop themes, DISCO, and forged themes.
- 🧠 **New mini-game: Banana Memory Match** — fresh 🧠 **Match** tab in the ✨ hub. A 4×4 board of eight banana-verse pairs (🍌🐒🌴👑🎩🧈🚀🎪): flip two cards a move, matches stay up, mismatches hide after a beat. Deals are deterministic from a seed, your **best clear** persists, and beating it pays **+6 coins** with a toast. Pure logic in `matchgame.rs` (16 tests), UI/wiring in `v19hub.rs`.
- 💾 Save-safe: settings + match state persist via `serde(default)` with atomic writes + backups; old saves stay valid. New demo hooks: `match`, `contrast`.
- 🧪 488 tests green (24 new).

## v18.0.0 — "The Peely Stack" (2026-12-23)
- 🍌 **New mini-game: Banana Stack** — a fresh 🍌 **Stack** tab in the ✨ hub. A banana slides side to side above your tower; drop it with the big **DROP** button, a click on the play area, or the **space** key. Land it clean and it snaps into place with a perfect-peel chime; clip the edge and the overhang gets **cut off**; miss entirely and the run is over. The tower slides faster the higher it climbs, and your **personal best** is kept (with a small coin bonus each time you beat it). Perfect streaks earn a toast. Pure, deterministic game logic in `stacker.rs`; rendering + wiring in `v18hub.rs`.
- 💾 **Save-safe** — the stack state and best persist via `serde(default)` with atomic writes + backups, so old saves stay valid. New demo hook: `stack`.
- 🧪 464 tests green (16 new Banana Stack tests).

## v17.0.0 — "The Real Calculator" (2026-12-22)
- 🧮 **Real expression engine** — scientific mode (`ƒx` button or press `S`) turns the keypad into a proper expression calculator: type `(2+3)×4^2−sqrt(16)÷2!+10%` and hit `=`. Full tokenizer + recursive-descent parser with **operator precedence and parentheses**, unary minus, right-associative powers, implicit multiplication (`2π`, `2(3+4)`), postfix factorial and percent (`%` = ÷100), and friendly error messages ("Div by zero!", "Unbalanced parens!", …). The legacy one-op-at-a-time calculator is untouched — sci mode is its own buffer.
- 🔬 **Scientific functions** — sin/cos/tan with a **DEG/RAD toggle key**, ln, log, sqrt, abs, x², xʸ, n! (0–170, computed exactly), constants **π** and **e**, and an **ANS** variable that references your last answer. Trig snaps epsilon noise so `sin(π)` is exactly 0.
- 💾 **Memory keys** — **M+ / M− / MR / MC** work on the evaluated expression (or the current answer), with an **M** indicator on the display. `ANS`, memory, DEG mode, and sci state all persist in the save file.
- ⌨️ **New 5×8 keypad** — memory row, parens/constants/ANS row, trig/sqrt/x² row, ln/log/xʸ/n!/% row, and the classic digits around ÷ C × ± − + =. Token-aware backspace removes whole function names; sci `C` clears the expression without resetting your banana streak; pressing an operator right after `=` continues from ANS, calculator-style. The display font shrinks adaptively (28→20→14) so long expressions stay readable, and the ticker strip hides in sci mode to keep everything on screen.
- Works in **Serious Mode** too — the slate UI gets the same `ƒx` toggle and expression keypad.
- Save-safe: new fields via `serde(default)` with atomic writes + backups. New demo hooks: `sci`, `sciall`.
- 🧪 448 tests green (15 expression-engine + 12 sci-keypad suites added).

## v16.0.0 — "The Golden Age" (2026-12-16)
- 🗺️ **Banana Quest Board** — three locals with something to say: **Mayor Gomos** (town pride), **Professor Peel** (science), and **Captain Zest** (adventure). Each runs a 4-quest chain; accept a quest, grind the goal (calcs, fishing, dives, casino, harvesting, coins...), turn it in for coins **and XP that feeds Peely's evolution**. Finish a chain and the giver retires with a compliment. Progress bars read your real lifetime stats.
- 🧪 **Banana Laboratory** — six reagents (Sap, Slime, Dew, Dust, Butter, Essence) trickle in from everything you already do: harvesting, fishing, delving, spinning, churning, calculating. Mix any two to discover one of **15 hybrid bananas**, each granting a permanent perk: +cave loot, +casino wins, +tycoon income, +fishing luck, +calc coins, shop discounts. The shelf caps at 999 of each; the discovery grid shows what's left to brew.
- 🚀 **Banana Space Program** — the hold-R rocket was a prototype. Build rockets for the **Moon → Mars → Asteroid Belt → Deep Fry** ladder (each leg unlocks the next), run missions, and pray to the RNG gods: every launch has a **15% fizzle chance**. Establish a colony and it pays **idle coins forever** (2/6/15/40 per second) plus a **Golden Peel** prestige trophy. Complete all four to conquer the banana-verse.
- 🔗 **The loop** — quests pay coins and XP,XP evolves Peely; activity drips reagents, hybrids perk up caves/casino/tycoon; colony income funds the next rocket. The Golden Age is a machine.
- Save-safe: quests/lab/space persist via `serde(default)` with atomic writes + backups. New demo hooks: `quests`, `lab`, `space`.
- 🧪 421 tests green.

## v15.0.0 — "The Deep End" (2026-12-16)
- ⛰️ **Banana Caves** — a roguelite delve. Descend procedurally-generated floors (seeded, so each run is its own maze of nonsense), fight 9 kinds of vegetable monsters plus the **Eggplant Empress** boss every 5th depth. Attack, defend, or flee; find artifacts in 4 rarities. If you die you keep **half** your coins and get a tombstone in the Hall of Dives — **cash out** to keep everything. The artifact shelf holds up to 24 trophies.
- 🎰 **Banana Casino** — the pot grows with every spin. Three bananas and you take **everything** in the progressive jackpot. 5-slot machine with weighted reels, a **VIP ladder** (Bronze → Platinum) that pays +2/5/10% on wins, and a **dice den** with three bets: Even Red (3.5x), Doubles (5.5x), Lucky Seven (5.5x). All coins go through the wallet — go win some back.
- 📖 **Banana Codex** — a 24-page encyclopedia of the whole banana-verse: creatures, places, and secrets across 6 categories. Pages unlock automatically as your stats grow (calcs, streaks, fishing, caves, casino, bourse, tycoon, 2048, rhythm, Peely care, achievements...). Locked pages show a hint. The Codex scans itself every few seconds — page the whole encyclopedia.
- The three loop together: delve for artifacts, gamble the coins, collect the pages.
- Save-safe: caves/casino/codex state persists via `serde(default)` with atomic writes + backups. New demo hooks: `caves`, `casino`, `codex`.
- 🧪 391 tests green.

## v14.0.0 — "The Culture Era" (2026-12-16)
- 🏛️ **The Banana Museum** — a grand hall where every achievement and every minigame trophy (2048 best tile, Tower Defense deepest wave + best score, Rhythm high score, fishing catches, league points, tycoon lifetime, bourse profit, best streak) gets a pedestal. Locked exhibits show as silhouettes with a hint; click one to read its plaque. **Curator Mode** lets you reorder the halls.
- 🌙 **Peely's Daily Life** — Peely now sleeps on a real schedule (asleep 22:00–07:00) and keeps a **dream journal** seeded by the day and your calc stats. A **daily care streak** pays growing coin bonuses: feed AND boop him in the same day and the streak climbs (and resets if you skip a day).
- 📈 **Bourse 2.0 — Banana News Network** — the market got a news desk. Random headlines shock individual asset prices and flash on the ticker, your **portfolio value gets a live sparkline**, and every day an anonymous **insider ape** posts a tip that is wrong more often than right (with a running accuracy stat).

## v13.0.1 — "The Declutter" (2026-12-16)
- 🧹 **Header cleanup** — the v13 additions had pushed the 🎩 Serious, 🏆 streak, voice, 🎨 theme, and 🔊 mute buttons on top of the "Banana Calc" title in the narrow window. The header is now two clean rows: the title gets the full width on top, and the icon buttons sit on their own right-aligned row below. Nothing overlaps, and the keypad still fits.

## v13.0.0 — "The Play Era" (2026-12-16)
- 📈 **Banana Bourse** — the live stock feed stops being wallpaper: BANAN, SLIP, PEEL, and MONK random-walk in real time with sparklines. Buy and sell whole shares with coins, track your portfolio, and watch your wealth feed a **sqrt-scaled income bonus (up to +50%)** into the Tycoon empire.
- 🐒 **Monkey Tower Defense** — the swarm that's been raiding since v2 finally has a target: your empire. Four lanes, seven columns, three tower types (Peel Slinger, Butter Barricade, Golden Cannon). Clear waves for coins, earn a Golden Peel every 5th wave — fail and the survivors raid 10% of your Tycoon vault.
- 🎵 **Peely Rhythm Game** — tap-along jukebox nonsense. The melody plays itself as notes cross the hit line; your taps add PERFECT/GOOD judgments, combos, and a persisted top-5 leaderboard. Finish at 90%+ accuracy to get paid.
- 🔗 **Everything ties together** — Bourse portfolio boosts Tycoon income, TD defends the Tycoon vault, and Rhythm pays out in coins for the shop.
- 🐛 **Found & fixed** — wallet/shop/tycoon/recipe/jukebox state was being saved but never restored on load (silently reset every restart). Now restored correctly, with v13 state added to the save file via `serde(default)`.
- 🧪 347 tests green. New demo hooks: `bourse`, `td`, `rhythm`, `v13sound`.

## v12.0.0 — "The Empire Era" (2026-12-16)
- 🏝️ **Banana Tycoon** — an idle banana empire. Buy farms, smoothie stands, peel refineries, monkey cafes, butter factories, and golden temples with coins; they earn passively while you calculate. Live weather boosts yields (peel demand + slipperiness), offline income is credited on launch, and **prestige** rebirths the empire for Golden Peels (+10% income each).
- 🍞 **Banana Recipe Book** — cook the garden, the fishing pond, and the butter churn into nonsense cuisine. A pantry fills automatically from harvests, catches, and churns; discover six recipes (Banana Bread, Hot Peely Cocoa, Peel Pizza, Monkey Sushi, Kraken Gumbo, Golden Banana Split) for coins, XP, and wearable titles (Gumbo Peely, Sous Peely).
- 🎵 **Peely Jukebox** — compose melodies note-by-note on the orchestra scale, save up to four tunes to a queue, and watch a banana-wave visualizer bounce during playback. Includes a deterministic **Song of the Day** generated from the date, and playback respects the v11 mute settings.
- The three systems tie the whole game together: garden/fishing/butter feed the kitchen, coins fund the empire, and weather boosts the yields.
- Save-safe: tycoon/recipe/jukebox state persists via `serde(default)` with atomic writes + backups. New demo hooks: `tycoon`, `recipe`, `jukebox`, `v12sound`.

## v11.0.0 — "The Economy Era" (2026-12-16)
- 🍌 **Banana Coin economy** — earn coins from every calculation (bigger numbers pay more, streaks pay bonuses), daily puzzles, and banked league points. Spend them in the new **Peely Coin Shop**: XP snacks, 2048 continues, mystery boxes, and wearable titles (Golden Peely, Speedy Peel).
- 🌤️ **Banana Weather** — a live forecast tab: emoji conditions, Peely mood, slipperiness + peel-demand meters, and snack advice driven by the real weather signal.
- ⚙️ **Settings panel** — toggles for master mute, keypress notes, effects & melodies, spoken voices, the desktop pet, and the ticker strip. All sound effects respect the mute atomics at the call site.
- 💾 **Save safety** — atomic writes with 3 rotating backups, newest-first fallback loading, plus one-click export/import of your save.
- 🧪 272 tests green. Demo hooks: `v11`, `shop`, `forecast`, `settings`, `v11sound`.

## v10.0.0 — "the Big 10" (2026-12-16)
- 🥚 **Peely Evolution** — Peely grows through 4 stages (Sprout → Kid → Prime → Wise Peely) on XP from boops, daily puzzles, and feedings. Hats unlock per stage.
- ⏪ **Banana Time Machine** — every calculation recorded; replay any moment from history.
- 🎨 **Theme Forge** — forge your own color themes and apply them live; they show up in the shop.
- 🃏 **Peely 2048** — full 2048 with banana tiles, D-pad + arrow keys, score/best tracking.
- 📸 **Banana Card Studio** — renders your best results as shareable banana cards, saved as real PNGs.
- 🏆 **Weekly Banana League** — tiers, deterministic rivals, promotion fanfares, weekly rollover.
- ✨ **Peely Hub** ties it all together in one tabbed window, plus a 12-cue sound suite.

## v9.0.0 — "Serious Business" (2026-12-16)
- 🎩 **Serious Mode** — a dual personality: slate panel, keyboard-only math, chaos shortcuts gated off. Hold the display 3s to escape the boringness.
- 🗞️ **Daily Banana Puzzle** — one deterministic absurd problem per day, 4 attempts, streaks, and a Wordle-style share text.
- 🐒 **Peely desktop pet** — `--pet` launches a frameless, always-on-top banana companion you can drag, boop, and send home.

## v8.0.0 — "Butter Era" (2026-12-15)
- 🎩 **Ask the Peel** — a banana magic 8-ball. Ask it anything, shake it, get a prophecy (read out loud by Peely).
- 🎣 **Banana Fishing** — cast into the Peel Ocean, fight for a catch across 4 rarity tiers (common → legendary), and fill a 12-slot collection book.
- 🧈 **Butter Churn** — mash bananas → smash → churn → golden butter. Mash too hard and you'll burn it.
- 🗣️ **Talkback mode** — Peely comments on your math: praises big numbers, hypes streaks, roasts divide-by-zero. Toggle with T.
- 🏆 **Hall of Fame** — a persistent trophy wall: longest streak, biggest number, best catch, fish landed, butter spread, questions asked, achievements. Saved between runs.
- 🐒 **Monkey Swarm** — big results and streak milestones summon banana-bandit raids. Or press the Raid button and start trouble yourself.
- 🌱 **Banana Garden** — plant seeds, water them, and harvest golden bananas across 5 plots.
- 🐍 **Peel Snake** — a hidden mini-game. Type S-N-A-K-E on the letter keys, steer with arrow keys, eat bananas, don't bite yourself.
- 🐉 **Boss Battles** — three giant banana bosses (Sir Peelington, The Bruise King, Mega Bunchzilla). Mash to chip their HP, manage your grip stamina, collect banana rewards.
- 🐛 Fixed overlapping melody notes racing on a shared temp file (cleaner radio/orchestra audio).
- 📦 Ships as a .deb package.

## v7.x — "Peak Nonsense"
- 🥷 Ninja Peel, 📈 Banana Futures, 🎺 Achievement Band, 🌋 Volcano Equals, 👽 UFO Abduction, 🎭 Pet Costumes, 🕹️ Calc-in-Calc, 📻 Lo-fi Banana Radio.

## v6.x
- 🚀 Rocket launch, 🌦️ Weather Wars, 🗣️ Talk to Peely, 👻 Haunted Calc, 🎰 Banana Slots.

## v5.x
- 🎨 Theme Shop, 🐒 Monkey Orchestra, ⬆️ Konami code, 22 achievements.

## v4.x and earlier
- The original calculator: peel, banana rain, streaks, confetti, the pet, and a pile of bananas.
