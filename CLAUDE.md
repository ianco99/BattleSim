# BattleSim

Multiplayer battle simulator and DM lab for the 5e rules (2014 = SRD 5.1, 2024 = SRD 5.2). Accounts, rooms, live battles that every room member sees, and characters players can claim when the DM allows it.

The DM's convenience comes before the rules. Players act within the rules; the DM can insist on anything the rules refuse, edit any number, undo any step and change the scene at any time. When a feature could be strict or easy to use, make it easy for the DM.

## Layout

| Folder | What it is |
|---|---|
| `server/crates/rules` | The rules engine. No IO, no async, no web, no logging. Deterministic from a seed. |
| `server/crates/content` | Loads and validates content JSON into typed definitions, builds characters, reads pasted stat blocks. |
| `server/crates/tactics` | Plays automatic combatants and simulates many battles at once (rayon). |
| `server/crates/api` | Axum binary: composition root, HTTP, WebSocket, auth, room actors, Postgres via sqlx. |
| `server/migrations` | SQL migrations. |
| `server/scripts` | `Database.ps1` for the local Postgres, and the local test accounts. |
| `content/srd-5.1`, `content/srd-5.2` | Classes, species, equipment, spells and monsters as JSON, one file per entry. |
| `web` | React + TypeScript + Vite, deployed to GitHub Pages. |

## Commands

```
cd server
powershell scripts/Database.ps1 -Action Start      # Create the first time; Stop, Status
cargo run -p api                                   # http://127.0.0.1:8080, settings in server/.env
cargo test --workspace                             # needs the local database, also writes the TypeScript types
cargo fmt --all
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo run -p content --example skirmish -- --edition srd-5.1 --monsters ghoul,skeleton --seed 16
cargo run -p content --example skirmish -- --edition srd-5.2 --heroes ser-aldric,mirelle,tobren --monsters ogre,ogre,wolf --seed 2

cd web
npm install
npm run dev        # http://localhost:5173/BattleSim/
npm test
npm run build      # tsc type check, then vite build into web/dist; needs VITE_API_URL
```

CI (`.github/workflows`) runs fmt, clippy and tests for `server/`, and tests, builds and deploys `web/` to Pages. The production API URL comes from the repository variable `API_URL`. `README.md` explains how to deploy.

## Architecture

`rules` is the engine-free logic. `tactics` and `api` use it, and `web` is a mirror: it draws state and sends intents, and it never resolves a rule. Composition roots are explicit and read top to bottom: `server/crates/api/src/main.rs` with `application_state.rs`, and `web/src/main.tsx` with `services/ApplicationServices.ts`.

### Battles and events

- A battle is an ordered log of `BattleEvent`s. Resolving an intent or a DM command produces events, and `apply(event)` is the only way battle state changes. Undo, replays and reconnects all build on this.
- `Battle` owns a `BattleState`, the dice and the event log. `BattleState` owns the `CombatantRoster` and the `TurnTracker`, and its `apply` is the only writer. The resolving code is `impl Battle`, split by topic into `combat/battle/`.
- Events carry their results (remaining hit points, the new life state, the new turn order). Resolution decides; `apply` only writes.
- A rejected intent records nothing: resolution checks every rule before it records its first event.
- What a battle saves must stay readable. Events hold whole stat blocks, so every field added to a type inside them needs `#[serde(default)]`. A saved battle that can't be read is kept in the database and the room starts an empty one.
- DM-only actions are `DungeonMasterCommand`s, kept apart from the `Intent`s that combatants submit. The API layer decides who may send which.
- `DungeonMasterCommand::ActFreely` wraps an intent ("Ignore limits" and "Do it anyway" in the web). It skips turns, ranges and conditions that prevent acting, and costs nothing.
- Combatants that are away (`SendAway`) are off the battlefield and out of the turn order, keep their state, and come back to where they stood.
- The edition belongs to the room and is a strategy. `Ruleset` is a trait with one method per mechanic that differs, implemented by `Srd51Ruleset` and `Srd52Ruleset`. `Edition::create_ruleset` is the only place that picks one. No code outside `rulesets/` names an edition: when a mechanic differs, add a method to `Ruleset`.

### Effects

- Content is data. A spell or feature is composed from effect primitives (`rules/src/effects`) in JSON. A new spell is new data; a new primitive is a new enum variant.
- An `Effect` happens at once. A `LastingEffect` stays: on each creature it becomes an `ActiveEffect`, which knows its `EffectSource` (creature and option) and its `EffectEnding`. When the same effect is on a creature twice, only the latest counts (`ActiveEffects::effects_that_count`). A `LastingEffectGroup` is the same thing started from inside an effect, for example after a failed save, and can get worse on a second failure.
- Every active condition has a `ConditionEnding`: when removed, after a turn in a given round, on a repeated saving throw, or when freed. `ConditionDuration` is the same thing as written in the JSON, before the battle turns it into rounds.
- A condition imposed by an effect belongs to that effect and ends with it. The same condition from another cause is stored separately and stays.
- A condition that ends when freed has a `Binding` (a web): it has its own armor class and hit points, any creature can attack it (`Intent::AttackBinding`), and some also allow an ability check (`Intent::BreakFree`).
- All direct damage of one hit is one `DamageDealt` event with one `DamagePart` per damage type. Damage behind a saving throw is a separate event. Damage shared by several creatures is rolled once: `Effect::with_damage_rolled` turns `Damage` into `RolledDamage`, which exists only in the engine and never in JSON.
- `EffectRequirement` says when an effect applies (creature type, hit points left, can be put in a condition).
- Bonus dice are `RollModifier`s and are recorded with the roll they changed.
- Damage and conditions from the DM are applied exactly as given: resistances and vulnerabilities only change damage from effects.
- What a condition does lives on `Condition`, and what exhaustion does lives on `Ruleset`. Attacks, movement and checks ask `ActiveConditions` and never match on a condition themselves. Being unseen (blinded, invisible, hidden) goes through `Combatant::can_see`.

### Attacks, special actions and spells

- `ActionOption` names one attack, special action, spell or trait of a stat block. Options with a `Recharge` are expended on use and roll a d6 at the start of each of the creature's turns.
- `ActionTargeting` says what an option aims at (its user, creatures, an area, a free space) and `ActionAim` is where a player aimed it. `combat/battle/targeting.rs` checks one against the other for special actions and spells alike.
- The first attack of a turn uses the action. If that attack belongs to the creature's `Multiattack`, the turn keeps the rest of it in `TurnState::remaining_attacks`. There is no separate Multiattack intent. Reactions are always a single attack.
- A `SpecialActionDefinition` has a `SpecialActionCost` (action, bonus action, free, legendary, or some attacks of the multiattack) and can spend a `ResourceCost` from the creature's `ResourcePool`s.
- A `Spell` says who it can target, how it is resolved (`SpellResolution`: automatic, attack roll, saving throw or a pool of hit points), its effects, and what it gains per upgrade (`SpellScaling`). `SpellDefinition` in `content` is the JSON file and creates the `Spell`. `InnateCasting`s in `Spellcasting` need no slot and have their own daily uses.
- A caster holds one `Concentration`. It is tested once per attack or spell, on the total damage, after every target is resolved. It ends by itself when the spell no longer affects anyone.
- A spell with a `SpellRepeat` acts again on later turns (`Intent::RepeatSpell`: Spiritual Weapon, Call Lightning).
- Weapon and spell attacks share `Battle::roll_attack`, which takes a `PreparedAttack`.
- `Battle::plan_spell`, `plan_special_action`, `plan_spell_repeat` and `plan_move` check an intent and list who it would affect without changing anything. The intents run the same checks. The web and the automatic player use them for previews.
- Legendary actions happen outside the creature's own turn. The engine lets a person use them at any such moment.

### Reactions and pauses

- A move that would leave an enemy's reach pauses the battle (`Battle::interrupted_move`). A reaction spell (Shield) or a Parry pauses it in the middle of an attack or a spell: `InterruptedAction` stores the `PendingAction` with its dice already rolled and one `ReactionOffer` per creature that may answer. This pause can happen inside the pause for opportunity attacks and is settled first.
- Until every offered reaction is taken or declined, only reaction intents and DM commands are accepted. The pause is recorded as events, so replays and reconnects restore it.
- Parrying is always a choice, offered on every melee hit.
- A readied action waits for the DM to say its trigger happened (`TriggerReadiedAction`). That pauses the battle the same way.

### Positions, spaces and areas

- Positions are in feet. The rules ask the battlefield for distances and never check whether it is a grid or a sketch.
- A creature fills an `OccupiedSpace`: a square on the grid, a circle on the sketch. Its position is the corner of that space.
- An area catches a creature when it covers the middle of any 5-ft square of its space (`AreaOfEffect::covers`). `MapPoint` counts half feet, so the middle of a square is a whole number. On the grid, a sphere is centered on a corner between squares.
- A `LastingArea` in the data becomes an `ActiveArea` (`rules/src/areas`), fixed or moving with its caster. It acts at `AreaMoment`s (appearing, entering, turn start, turn end), at most once per creature and turn.
- A move has a `MovementSource`: the turn's movement, or a special move (Aggressive, a readied move) with its own allowance that leaves the turn's movement alone.
- A grapple is a condition held by another creature (`combat/battle/maneuvers.rs`). It ends when the DM ends it, when the grappler lets go or can no longer act, when the two are apart, or when the target escapes: an action and a Strength (Athletics) or Dexterity (Acrobatics) check. That check is against the difficulty class printed on the attack or, without one, whatever the edition says (2014: the grappler's Athletics; 2024: 8 + Strength + proficiency).
- Hiding works anywhere by default. The DM can turn on `SetFieldOfViewHiding`, and then a creature an enemy can see cannot hide. `Combatant::has_in_view` answers that question.

### Creatures and content

- Traits that change the rules are `CreatureTrait` variants, and what they do lives in `combat/battle/creature_traits.rs` and `creature_traits_with_effects.rs`.
- `LifeState::Alive` means above 0 hit points. Being unconscious is a condition, so a sleeping creature is alive and unconscious.
- `ContentLibrary::load(edition, folder)` reads `content/<edition id>/<entry folder>/*.json`. Adding a file adds an entry; no code lists them. Unknown fields are errors, and each entry checks itself (`ContentEntry::check`).
- What the engine cannot do yet for a monster or a spell goes in its `manual_features` or `manual_effect`, so the DM can see it and run it by hand. Remove it from there when the engine learns it.
- `CharacterBuilder` turns `CharacterChoices` (class, species, level and everything chosen) into a `CharacterSheet` with its stat block. Classes and species give `Grant`s per level.
- `stat_block_text` reads a pasted stat block into a `MonsterDefinition`. Whatever it does not fully understand stays as the original text for the DM.

### Automatic combatants

- `AutomaticPlayer` plays one intent at a time. `AutomaticController` collects candidates from the advisors (attacks, special actions, spells, areas), `EffectAppraiser` gives each a value, and the best one the battle accepts is played.
- When a turn ends, whoever ends it, `AutomaticPlayer::end_turn` first lets every automatic legendary creature use one legendary action. If that pauses the battle for a reaction, the turn ends by itself after the answer.
- `simulation/BattleSimulator` plays many copies of a battle in parallel. The same seed gives the same report on any number of threads.

### Rooms

- Each open room is an actor (`TableActor`): a tokio task that owns its `RoomTable`, takes `TableCommand`s on an `mpsc` channel and answers each connection on its own channel. Rooms run in parallel and never share a lock.
- After every change the actor sends each `Audience` (the DM, the players) the complete `TableView` it may see, plus the new log lines. The web keeps no battle state of its own and never sees what is hidden from it.
- A `RoomTable` is the battle, the settings, the drawings, the scenes and the history. `handle(request)` either changes it and returns the `TableChange`s to save, or leaves it as it was.
- `TableHistory` holds the last 200 changes with their differences for undo and redo. After a restart, undoing goes step by step through the saved battle. Undoing pauses the automatic combatants.
- A `Scene` keeps a battlefield, a map, drawings and who waits there. Switching scenes sends those who stay behind away.
- `CombatantNames::fill_in` replaces combatant IDs in messages, so nobody reads the name of a creature they can't see.

### Accounts and protocol

- Auth uses bearer session tokens, not cookies, because the Pages site and the API are on different sites. Only the SHA-256 of a token is stored, and the WebSocket sends it in its first message, never in the URL.
- Protocol types are Rust structs. TypeScript types are generated from them with `ts-rs` into `web/src/protocol/generated/` when the tests run; never edit those by hand.
- `web/src/services` holds the stores (`Store<TState>` read through `useStore`). `RoomConnection` is the live connection, `TableToolStore` is what the user is doing with the pointer, `TableModel` answers questions about the current view, and `battlefield/BattlefieldGeometry` turns points on the screen into spaces.

### Tests

- Each crate has one integration test program, `tests/integration/main.rs`, with one module per topic and shared fixtures next to it. Add a `mod` line for a new file.
- `every_ability_tests.rs` uses every spell and special action of every creature once. `printed_numbers_tests.rs` and `printed_spells_tests.rs` compare the data with the numbers printed in the SRD.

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

- Only SRD 5.1 and SRD 5.2 content ships (CC-BY-4.0). Do not add text, names or mechanics from non-SRD books, renamed or not. The homebrew editor is where a DM adds anything else, privately.
- Every content entry has an `id` and a separate `display_name`.
- The public name of the site must not use the "D&D" or "Dungeons & Dragons" trademarks. The site carries the CC-BY attribution statement.
