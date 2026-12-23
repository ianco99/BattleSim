# BattleSim

A battle simulator and DM lab for the 5e rules, in both the 2014 and the 2024 edition. The DM opens a room, puts creatures on a battlemap or a hand-drawn sketch, and everyone in the room sees the same battle live. Players join with an invite code and play the characters the DM lets them claim. Any creature can also play by itself.

The rules engine enforces the rules for the players. The DM can overrule it at any time: insist on a refused action, edit any number, undo any step, measure, draw, and switch scenes.

## What you need

- Rust (stable, 2024 edition) with the MSVC build tools
- Node 26
- PostgreSQL 17

## Run it on your computer

1. Download the PostgreSQL 17 **zip** for Windows from <https://www.enterprisedb.com/download-postgresql-binaries> and unpack it into `.local/`, so that `.local/pgsql/bin/initdb.exe` exists. Git ignores that folder.
2. Create the database and its settings. This is needed once.

   ```
   cd server
   powershell scripts/Database.ps1 -Action Create
   copy .env.example .env
   ```

3. Start the server. It creates its tables by itself.

   ```
   cargo run -p api
   ```

4. Start the website in a second terminal, and open <http://localhost:5173/BattleSim/>.

   ```
   cd web
   npm install
   npm run dev
   ```

After restarting the computer, start the database again with `powershell scripts/Database.ps1 -Action Start`.

To try a room alone, register two accounts and use a private window for the second one. `server/scripts/development-accounts.json` lists names for local test accounts.

A battle in the terminal, without server or database:

```
cd server
cargo run -p content --example skirmish -- --edition srd-5.1 --monsters ghoul,skeleton --seed 16
```

## Tests

```
cd server
cargo test --workspace     # needs the database

cd web
npm test
```

The server tests also write the TypeScript types in `web/src/protocol/generated/`.

## Reading the code

`CLAUDE.md` explains how the parts work together. This order goes from the inside to the outside, and every stop only needs the ones before it:

1. **Dice and creatures.** `server/crates/rules/src/dice/`, then `combatants/stat_block.rs` and `combatants/combatant.rs`.
2. **A battle.** `combat/intent.rs` (what a creature can ask for), `combat/battle_event.rs` (what can happen), `combat/battle_state.rs` (`apply`, the only writer) and `combat/battle.rs` (`submit`).
3. **One attack from start to end.** `combat/battle/attacks.rs`, then `combat/battle/effects.rs` and `effects/effect.rs`.
4. **The two editions.** `rulesets/ruleset.rs` and its two implementations.
5. **Content.** `content/srd-5.1/monsters/ghoul.json` next to `server/crates/content/src/monsters/monster_definition.rs`, then `content_library.rs`.
6. **Automatic creatures.** `server/crates/tactics/src/automatic_player.rs`, `automatic_controller.rs` and `effect_appraiser.rs`.
7. **The server.** `server/crates/api/src/main.rs`, `application_state.rs` and `api_router.rs`. Then `accounts/`, and for the live rooms `tables/room_socket.rs`, `tables/table_actor.rs` and `tables/room_table.rs`.
8. **The website.** `web/src/main.tsx`, `services/ApplicationServices.ts` and `services/RoomConnection.ts`. Then `features/room/RoomPage.tsx` and `features/battlefield/BattlefieldView.tsx`.

The tests in `server/crates/rules/tests/integration/` are short and show each rule by example. `battle_tests.rs` is a good first one.

## Put it online

The website goes to GitHub Pages. The server needs a host that keeps a program running. These steps use the free plans of Render and Neon, and none of them has been tried yet.

1. **Database.** Create a Postgres 17 project on [Neon](https://neon.com) and copy its connection string.
2. **Repository.** Create a GitHub repository named `BattleSim` and push the `main` branch. With another name, change `base` in `web/vite.config.ts`.
3. **Server.** In [Render](https://render.com), create a Blueprint from the repository. It reads `render.yaml` and asks for two values:
   - `DATABASE_URL`: the connection string from Neon.
   - `ALLOWED_ORIGINS`: `https://<your GitHub name>.github.io`, without a path or a slash at the end.
4. **Website.** In the repository settings on GitHub:
   - Under *Pages*, choose *GitHub Actions* as the source.
   - Under *Secrets and variables → Actions → Variables*, add `API_URL` with the address of the server, for example `https://battlesim-api.onrender.com`.
   - Run the *Web* workflow again.

On the free plan the server falls asleep when nobody plays, and the first visit then waits about a minute.

The login limits count attempts per address. Behind Render the server reads the visitor's address from the header named in `CLIENT_ADDRESS_HEADER`. After deploying, check that it holds the address of the visitor and not one of Render's.

## License of the content

This work includes material from the System Reference Document 5.1 and the System Reference Document 5.2 by Wizards of the Coast LLC, both available under the Creative Commons Attribution 4.0 International License (<https://creativecommons.org/licenses/by/4.0/legalcode>). The License page of the website carries the full statements.
