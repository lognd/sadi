+++
id = "01M71NW5V77K965Q8RAF862B6R"
title = "crunk release lacks tokens subcommand: tokens.css drift not checked in CI"
type = "bug"
category = "done"
outcome = "wont-fix"
priority = "medium"
reporter = "lognd"
created = "2026-11-10T02:51:25Z"
updated = "2026-12-14T17:22:26Z"
scope = ["web/src/tokens.css", ".github/workflows/ci.yml"]
+++

found while working EJ231JH: release frob-v0.532.0 crunk has only schema/check/doctor; add crunk tokens --check to CI once a release ships it
