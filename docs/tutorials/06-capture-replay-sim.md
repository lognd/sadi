# 6. Capture, replay and the simulator

Status: current

Record every byte of a run, then replay it offline:

```
cargo run -p sadi-proto --example hwprobe -- stream-60s-with-gap-stats --port <PORT> --out captures
cargo run -p sadi-proto --example hwprobe -- stream-60s-with-gap-stats --replay captures/<file>.bin
```

The simulator (`--sim clean|noisy|drifting|...`) behaves like a board without
hardware and can inject faults; see [device/simulator.md](../device/simulator.md)
and [device/sim-faults.md](../device/sim-faults.md).
