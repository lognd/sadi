# Redo plan: sadi becomes the SADI v2.7 firmware repo plus tutorials

Status: current

## 1. Survey (what the repo is today)

- `crates/sadi-proto`: Rust codec, session state machine, serial/replay/sim transports, optional v3.41 codec, `hwprobe` example.
- `crates/sadi-py`: PyO3 bindings of sadi-proto for the Python app.
- `python/sadi`: the lab application (server, jobs, store, labs, plugins, uncertainty, bench, doctor, synthetic).
- `web/`: React/Vite planner and live-view UI (crunk-covered).
- `docs/`: about 100 pages, mostly app, UX, labs, plugins and process docs; plus `protocol.md` (reverse-engineered wire protocol) and `protocol-vectors.json`.
- `packaging/`: `udev/99-sadi.rules` (needed to flash/run on Linux) and `build_ui.py` (app only).
- `tickets/`, `changelog.d/`, `frob.*`: frob ledger and config (kept).

Finding: the repo contains NO firmware source and no `.hex`. The only firmware here is knowledge of the vendor images (`SADI_MOM_v1.003.hex`, `SADI-3.41HS.hex`, ATxmega64A3U) recovered by disassembly. Nothing in the tree mentions SADI v2.7. See open questions.

## 2. What stays

- `docs/protocol.md`, `docs/protocol-vectors.json`, `docs/vendor-lib30-reference.txt`, `docs/hardware-verification.md`, `docs/hardware/`: the device protocol.
- `crates/sadi-proto` (codec, session, serial, sim, v3, hwprobe): the reference host for talking to and testing the device.
- `packaging/udev/99-sadi.rules`: needed to use the board on Linux.
- Device docs under `docs/device/` and `docs/sadi-proto.md`.
- frob files: `frob.toml`, `frob.lock`, `tickets/`, `changelog.d/`, toolchain and lint configs.
- The rebuilt firmware core in `crates/sadi-fw` (open question 1 resolved).

## 3. What is removed or moved (needs owner approval)

Nothing is removed by this plan's first commits. Proposed, each removal to be done by explicit single-path `git rm` after approval:

| Area | Proposal |
|---|---|
| `web/` (planner, live view, e2e, docs-shots) | remove; only a tutorial site would justify crunk-covered HTML/CSS |
| `python/sadi/**`, `python/tests/**` | remove (app, plugins, labs, jobs, store, uncertainty, doctor, synthetic, bench) |
| `crates/sadi-py` | remove with the Python app (its only consumer) |
| `packaging/build_ui.py` | remove with web |
| `tools/check_typani_collisions.py` | remove with Python |
| app/lab/UX/plugin docs (`docs/web`, `docs/labs`, `docs/lctt`, `docs/core`, `docs/api`, `docs/jobs`, `docs/store`, `docs/server`, `docs/uncertainty`, `docs/bench`, plugins, ux, user-guide*, live-view, usability-report, e2e*) | remove; history stays in git |
| `README.md`, `docs/index.md`, `docs/plan.md`, `docs/architecture.md` | rewrite for the firmware scope |

Count is about 400 tracked files outside tickets, so this needs per-path commands; an owner-approved manifest is better than ad hoc deletion.

## 4. Tutorial outline (`docs/tutorials/`)

1. What the SADI v2.7 is: board, ports, ranges, what the firmware does.
2. Get the firmware: build or download the image, verify it.
3. Flash it (PDI programmer, udev rules, driver notes).
4. Connect and verify: `hwprobe`, expected version reply.
5. Talk to it: packet framing, commands, reading data (from `protocol.md`).
6. Capture and replay data; using the simulator without a board.
7. Troubleshooting (saturation, resync, port selection).
8. Reference: protocol tables and vectors.

## 5. Steps

1. This plan and tickets.
2. Resolve open questions; obtain firmware source.
3. Approved removals, one path per commit step.
4. Rewrite README and docs index.
5. Write tutorials; if a tutorial site is kept, cover it with crunk.
6. Run `frob check`, `cargo test -p sadi-proto`.

## 6. Open questions

1. RESOLVED: the owner approved a from-scratch rebuild from the protocol docs; the source-recovery route is dropped (ticket 01M9PZCGZK0E3HPD4BQTSE81V1). The portable core is `crates/sadi-fw`; the XMEGA HAL and image build need hardware.
2. Is the v1.003/3.41 protocol work the right basis for v2.7, or does v2.7 differ?
3. Keep `sadi-proto` and `hwprobe` as the tutorial host tooling?
4. Approve the removal table in section 3?
