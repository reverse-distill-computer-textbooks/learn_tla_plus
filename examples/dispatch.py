"""Explicit graph for Dispatch.tla, with stuttering and weak fairness."""
from collections import deque
import sys

NEXT = {"Idle": ("Request", "Waiting"), "Waiting": ("Enable", "Ready"),
        "Ready": ("Serve", "Idle")}


def successors(s):
    return (NEXT[s], ("Stutter", s))


def explore(fair_serve):
    obligations = {"Enable", "Serve"} if fair_serve else {"Enable"}
    paths = {"Idle": ()}
    queue = deque(["Idle"])
    while queue:
        s = queue.popleft()
        for action, dest in successors(s):
            if dest not in paths:
                paths[dest] = paths[s] + (action,)
                queue.append(dest)

    # Discharge requires a visit to Idle. A finite-state counterexample
    # eventually stays in the pending subgraph {Waiting, Ready}.
    # Its sole non-self edge is Waiting -> Ready, so every recurrent run
    # there eventually loops at exactly one state. Examine both loops.
    for s in paths:
        if s == "Idle":
            continue
        loop = ("Stutter",)
        continuously_enabled = {NEXT[s][0]}
        if (continuously_enabled & obligations) <= set(loop):
            return len(paths), (paths[s], s, loop)
    return len(paths), None


def test():
    assert explore(True) == (3, None)
    assert explore(False) == (3, (("Request", "Enable"), "Ready", ("Stutter",)))
    assert ("Stutter", "Waiting") in successors("Waiting")
    assert ("Stutter", "Ready") in successors("Ready")


if __name__ == "__main__":
    if sys.argv[1:] == ["--test"]:
        test()
    for fair_serve in (True, False):
        count, lasso = explore(fair_serve)
        label = "fair" if fair_serve else "unfair"
        if lasso is None:
            print(f"{label}: {count} states; every pending request clears")
        else:
            stem, state, cycle = lasso
            print(f"{label}: {count} states; {' -> '.join(stem)} -> {state}; repeat {cycle[0]}")
