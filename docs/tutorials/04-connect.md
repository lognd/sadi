# 4. Connect and verify

Status: current

Plug in the board over USB, then list ports with the pilot tool:

```
cargo run -p sadi-proto --example hwprobe -- enumerate
cargo run -p sadi-proto --example hwprobe -- query --port <PORT>
```

`query` sends the Query command only (read-only) and prints the firmware
version. Reset is never sent without `--allow-reset`. Full options are in
[device/hwprobe.md](../device/hwprobe.md). No board? Use `--sim clean`.
