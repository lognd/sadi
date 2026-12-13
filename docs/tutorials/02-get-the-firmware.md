# 2. Get the firmware

Status: current

Source and images live under `firmware/` (see [firmware/README.md](../../firmware/README.md)).
Check what is present, then verify an image before flashing it:

```
sha256sum firmware/images/<image>.hex
```

Compare with the checksum recorded in `firmware/README.md`. If `firmware/src/`
and `firmware/images/` are empty the source has not been recovered yet.
