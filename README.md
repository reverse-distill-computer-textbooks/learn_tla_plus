# Learn TLA+: Study Companion

Original notes aligned to [Hillel Wayne’s Learn TLA+](https://learntla.com/), source revision [09840bfc2ee9a88cdbedb672be77a6c73942fe16](https://github.com/hwayne/learntla-v2/tree/09840bfc2ee9a88cdbedb672be77a6c73942fe16/docs). This follows that revision’s Introduction, Core, Topics, Examples, and Reference navigation, not the author’s separate 2018 print book. Chapter and section numbers are editorial. Navigation pages and upstream stubs are identified as such, rather than presented as completed upstream lessons.

Run `python3 -m http.server 8000 --bind 127.0.0.1` from the repository root and visit <http://127.0.0.1:8000/>. Markdown rendering and highlighting use pinned CDN dependencies. This repository is private and does not claim a public Pages deployment.

## Fair dispatch lab

Download the official [TLA+ tools v1.7.4](https://github.com/tlaplus/tlaplus/releases/tag/v1.7.4) and set `TLA2TOOLS` to the absolute path of its JAR. From the repo root:

```sh
lab=$(mktemp -d)
cp examples/Dispatch* "$lab/"
(
  cd "$lab"
  java -cp "$TLA2TOOLS" tlc2.TLC -workers 1 -config Dispatch.cfg Dispatch.tla
  # Expected failure: a pending request can remain Ready forever.
  java -cp "$TLA2TOOLS" tlc2.TLC -workers 1 -config DispatchUnfair.cfg Dispatch.tla
)
python3 examples/dispatch.py --test
python3 examples/dispatch.py
rustc --edition=2021 --test examples/dispatch.rs -o /tmp/dispatch-test
/tmp/dispatch-test
rustc --edition=2021 examples/dispatch.rs -o /tmp/dispatch
/tmp/dispatch
```

The companion implementations explore the same finite state machine, including stuttering accepted by their explicit fairness checks. They are not generic TLA+ interpreters. This example has one outstanding request at a time and verifies no production scheduler. The license applies only to original companion material.
