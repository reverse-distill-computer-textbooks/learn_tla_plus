//! Explicit liveness graph matching Dispatch.tla, including stuttering.
use std::collections::{HashMap, VecDeque};

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
enum Phase { Idle, Waiting, Ready }
use Phase::*;
type Path = Vec<&'static str>;
type Lasso = (Path, Phase, &'static str);

fn advance(s: Phase) -> (&'static str, Phase) {
    match s {
        Idle => ("Request", Waiting),
        Waiting => ("Enable", Ready),
        Ready => ("Serve", Idle),
    }
}

fn successors(s: Phase) -> [(&'static str, Phase); 2] {
    [advance(s), ("Stutter", s)]
}

fn explore(fair_serve: bool) -> (usize, Option<Lasso>) {
    let mut paths = HashMap::from([(Idle, Path::new())]);
    let mut todo = VecDeque::from([Idle]);
    while let Some(s) = todo.pop_front() {
        for (action, dest) in successors(s) {
            if !paths.contains_key(&dest) {
                let mut prefix = paths[&s].clone();
                prefix.push(action);
                paths.insert(dest, prefix);
                todo.push_back(dest);
            }
        }
    }
    // The pending graph has only one edge between distinct states,
    // so any infinite pending suffix settles on one of these two loops.
    for s in [Waiting, Ready] {
        let (enabled, _) = advance(s);
        let must_run = enabled == "Enable" || (fair_serve && enabled == "Serve");
        let (repeat, _) = successors(s)[1];
        if (!must_run || enabled == repeat) && paths.contains_key(&s) {
            return (paths.len(), Some((paths[&s].clone(), s, repeat)));
        }
    }
    (paths.len(), None)
}

fn main() {
    for fair_serve in [true, false] {
        let label = if fair_serve { "fair" } else { "unfair" };
        let (n, lasso) = explore(fair_serve);
        match lasso {
            None => println!("{label}: {n} states; every pending request clears"),
            Some((path, state, cycle)) =>
                println!("{label}: {n} states; {} -> {state:?}; repeat {cycle}", path.join(" -> ")),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn fairness_is_sufficient() {
        assert_eq!(explore(true), (3, None));
    }
    #[test]
    fn without_serve_fairness_ready_can_stutter() {
        assert_eq!(explore(false), (3, Some((vec!["Request", "Enable"], Ready, "Stutter"))));
        assert!(successors(Waiting).contains(&("Stutter", Waiting)));
    }
}
