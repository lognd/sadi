# 2. Get the firmware

Status: current

## Vendor images

The images come from the vendor kit
`SADI+2.7+firmware+and+avrdude+8+x64.zip`, which also contains `avrdude` and two
batch files. This repository does not redistribute them: download the kit from
the [vendor page](https://www.ootbelec.com/store/p/sadi) (direct link in
[sources](../sources.md)) and check your copy against
the hashes listed there:

```sh
sha256sum SADI_MOM_v1.003.hex
```

On Windows PowerShell use `Get-FileHash SADI_MOM_v1.003.hex`.

The vendor's LabVIEW kit, `SADI_MOM_V1_2.zip`, carries a byte-identical MOM
image with its own flashing script ([sources](../sources.md)).

## Replacement core

`crates/sadi-fw` is a rewrite of the MOM protocol logic. It runs on your
computer only; there is no board image yet:

```sh
cargo test -p sadi-fw
```

See [firmware/README.md](../../firmware/README.md).
