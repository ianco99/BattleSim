# BattleSim

Multiplayer battle simulator for the 5e rules (2014 = SRD 5.1, 2024 = SRD 5.2). Accounts, rooms, live battles that every room member sees, and characters players can claim when the DM allows it.

## Layout

| Folder | What it is |
|---|---|
| `server/crates/rules` | The rules engine. No IO, no async, no web, no logging. Deterministic from a seed. |
| `server/crates/content` | Loads and validates content JSON into typed definitions. |
| `server/crates/api` | Axum binary: composition root, HTTP, WebSocket, auth, room actors, Postgres via sqlx. |
| `server/migrations` | SQL migrations. |
| `content/srd-5.1`, `content/srd-5.2` | Classes, species, spells and monsters as JSON, one file per entry. |
| `web` | React + TypeScript + Vite, deployed to GitHub Pages. |

## Commands

```
cd server
cargo build
cargo test --workspace
cargo fmt --all
cargo clippy --workspace --all-targets -- -D warnings
cargo run -p content --example skirmish -- --edition srd-5.1 --monsters ghoul,skeleton --seed 16
cargo run -p content --example skirmish -- --edition srd-5.2 --heroes ser-aldric,mirelle,tobren --monsters ogre,ogre,wolf --seed 2
cargo run -p api

cd web
npm install
npm run dev        # http://localhost:5173/BattleSim/
npm run build      # tsc type check, then vite build into web/dist
```

CI (`.github/workflows`) runs fmt, clippy and tests for `server/`, and builds and deploys `web/` to Pages. The production API URL comes from the repository variable `API_URL`.

## Architecture

- `rules` is the engine-free logic. `api` is a thin shell around it. `web` is a mirror: it draws state and sends intents, and it never resolves a rule.
- A battle is its seed plus an ordered log of `BattleEvent`s. Resolving an intent or a DM command produces events, and `apply(event)` is the only way battle state changes. Replays, DM rewind and reconnects all build on this.
- `Battle` owns a `BattleState`, the dice and the event log. `BattleState` owns the `CombatantRoster` and the `TurnTracker`, and its `apply` is the only writer. The resolving code is `impl Battle`, split by topic into `combat/battle/`.
- Events carry their results (remaining hit points, the new life state, the new turn order). Resolution decides; `apply` only writes. The TypeScript client mirrors the same events without reimplementing any rule.
- A rejected intent records nothing: resolution checks every rule before it records its first event.
- DM-only actions are `DungeonMasterCommand`s, kept apart from the `Intent`s that combatants submit. The API layer decides who may send which.
- Content is data. A spell or feature is composed from effect primitives (`rules/src/effects`) in JSON. A new spell is new data; a new primitive is a new enum variant.
- `ContentLibrary::load(edition, folder)` reads `content/<edition id>/<entry folder>/*.json`. Adding a file adds an entry; no code lists them. Unknown fields are errors, and each entry checks itself (`ContentEntry::check`).
- What the engine cannot do yet for a monster or a spell goes in its `manual_features`, so the DM can see it and run it by hand. Remove it from there when the engine learns it.
- All direct damage of one hit is one `DamageDealt` event with one `DamagePart` per damage type. Damage behind a saving throw is a separate event.
- Every active condition has a `ConditionEnding`: when removed, after a turn in a given round, on a repeated saving throw, or when freed. The timed ones are checked when the creature's turn ends. `ConditionDuration` is the same thing as written in the JSON, before the battle turns it into rounds.
- A condition that ends when freed has a `Binding` (a web): it has its own armor class and hit points, any creature can attack it (`Intent::AttackBinding`), and some also allow an ability check (`Intent::BreakFree`).
- The first attack of a turn uses the action. If that attack belongs to the creature's `Multiattack`, the turn keeps the rest of it in `TurnState::remaining_attacks`. There is no separate Multiattack intent. Reactions are always a single attack.
- `ActionOption` names one attack, special action or spell of a stat block. Options with a `Recharge` are expended on use and roll a d6 at the start of each of the creature's turns.
- A special action has effects and a target but no attack roll.
- A `Spell` says who it can target (`SpellTargeting`), how it is resolved (`SpellResolution`: automatic, attack roll or saving throw), its effects, and what it gains per upgrade (`SpellScaling`: one upgrade per slot level above its own, or at caster levels 5, 11 and 17 for a cantrip). `SpellDefinition` in `content` is the JSON file and creates the `Spell`.
- A spell that lasts has `lasting_effects` and a `SpellDuration`. On each creature it affects it becomes an `ActiveSpell`, which knows its `SpellSource` (caster and spell) and its `SpellEnding`. When the same spell affects a creature twice, only the latest casting counts (`ActiveSpells::effects_that_count`).
- A condition imposed by a spell belongs to that spell and ends with it. The same condition from another cause is stored separately and stays.
- Bonus dice from spells are `SpellRollModifier`s and are recorded with the roll they changed.
- A caster holds one `Concentration`. It is tested once per attack or spell, on the total damage, after every target is resolved. It ends by itself when the spell no longer affects anyone.
- A reaction spell (Shield) pauses the battle in the middle of an attack or a spell: `ActionInterrupted` stores the `PendingAction` with its dice already rolled, `Intent::CastReactionSpell` or `DeclineReaction` answers it, and `Battle::settle_interrupted_action` finishes it. This pause can happen inside the pause for opportunity attacks and is settled first.
- `Battle::plan_spell` checks a casting and lists who it would affect without changing anything. `Intent::CastSpell` runs the same check. Clients and the AI use it to preview areas.
- Weapon and spell attacks share `Battle::roll_attack`, which takes a `PreparedAttack`.
- Damage shared by several creatures is rolled once: `Effect::with_damage_rolled` turns `Damage` into `RolledDamage`, which exists only in the engine and never in JSON.
- A creature is in an area when the middle of its space is (`AreaOfEffect::covers`). `MapPoint` counts half feet, so the middle of a grid square is a whole number. On the grid, a sphere is centered on a corner between squares.
- Traits that change the rules are `CreatureTrait` variants, and what they do lives in `combat/battle/creature_traits.rs`.
- A move has a `MovementSource`: the turn's movement, or a special move (Aggressive, a readied move) with its own allowance that leaves the turn's movement alone.
- Damage and conditions from the DM are applied exactly as given: resistances and vulnerabilities only change damage from effects.
- The edition belongs to the room and is a strategy. `Ruleset` is a trait with one method per mechanic that differs, implemented by `Srd51Ruleset` and `Srd52Ruleset`. `Edition::create_ruleset` is the only place that picks one. No code outside `rulesets/` names an edition: when a mechanic differs, add a method to `Ruleset`.
- Hiding works anywhere by default. The DM can turn on `SetFieldOfViewHiding`, and then a creature an enemy can see cannot hide. `Combatant::has_in_view` answers that question.
- Positions are in feet. The rules ask the battlefield for distances and never check whether it is a grid or a sketch.
- A move that would leave an enemy's reach pauses the battle (`Battle::interrupted_move`). Until every offered reaction is taken or declined, only reaction intents and DM commands are accepted. The pause is recorded as events, so replays and reconnects restore it.
- A readied action waits for the DM to say its trigger happened (`TriggerReadiedAction`). That pauses the battle the same way.
- What a condition does lives on `Condition`, and what exhaustion does lives on `Ruleset`. Attacks, movement and checks ask `ActiveConditions` and never match on a condition themselves. Being unseen (blinded, invisible, hidden) goes through `Combatant::can_see`.
- `LifeState::Alive` means above 0 hit points. Being unconscious is a condition, so a sleeping creature is alive and unconscious.
- Each room is an actor: a tokio task that owns its battle, takes commands on an `mpsc` channel and publishes events on a `broadcast` channel.
- Protocol types are Rust structs. TypeScript types are generated from them with `ts-rs` into `web/src/protocol/generated/`; never edit those by hand.
- Composition roots are explicit and read top to bottom: `server/crates/api/src/main.rs` and `web/src/main.tsx`.
- Auth uses bearer session tokens, not cookies, because the Pages site and the API are on different sites. Only the SHA-256 of a token is stored.

## Conventions

These are Ian's global rules applied to Rust and TypeScript.

- No comments, except a short `//TODO:` for unfinished work. When something is unclear, rename or extract until it is not.
- No `utils`, `helpers`, `common` or `misc` modules and no grab-bag free functions. Behaviour goes in `impl` blocks (Rust) or classes (TS) on the type that owns the data. React components are function components because React requires it; logic they need lives in classes.
- Explicit types on every `let`/`const` binding, parameter and return. No `any`. No `as` casts to silence the compiler.
- Long, descriptive names, no abbreviations: `ApplicationProperties`, not `AppProps`. IDs are written `ID`: `CombatantID` in Rust types, `combatantID` in TS. Rust fields and functions stay `snake_case` because the compiler requires it: `combatant_id`.
- Booleans start with `is`, `has` or `can`. Maps are named `<value>_by_<key>` / `<value>By<Key>`.
- Logic code prefers plain `for` loops over iterator or array method chains. `.map` in JSX to render a list is fine.
- Numbers in the rules: `u32` for anything that is never negative (ability scores, hit points, armor class, die sizes and results, damage, rounds, IDs). `i64` for modifiers and bonuses, and for any total a modifier was added to. Every `u32` converts to `i64` without loss (`i64::from`), so the rules need no `as` casts.
- Read-only state: private fields plus getter methods in Rust, `public readonly` fields in TS.
- Guard clauses return early. Errors are dedicated types (`thiserror` in Rust) with messages that name the thing and its IDs. No `unwrap()` outside tests and startup.
- One primary type per file, named after the file.
- Indentation is four spaces everywhere. Rust formatting is whatever `cargo fmt` produces.
- Patterns are written by hand (actors, the store, the event log, the AI). Cryptography and serialization come from vetted crates.

## Content and license

- Only SRD 5.1 and SRD 5.2 content ships (CC-BY-4.0). Do not add text, names or mechanics from non-SRD books, renamed or not.
- Every content entry has an `id` and a separate `display_name`.
- The public name of the site must not use the "D&D" or "Dungeons & Dragons" trademarks. The site carries the CC-BY attribution statement.
