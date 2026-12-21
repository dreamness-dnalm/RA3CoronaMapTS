//! Explicit finite transition systems. Dead ends stutter for one more frame forever.
use super::*;
use std::collections::{HashSet, VecDeque};
type Set = HashSet<usize>;

struct Graph<'s> {
    names: Vec<&'s str>,
    flags: Vec<HashSet<&'s str>>,
    edges: Vec<Vec<usize>>,
    parent: Vec<Option<usize>>,
    reachable: Vec<usize>,
}
impl Graph<'_> {
    fn path(&self, mut end: usize) -> Vec<usize> {
        let mut path = vec![end];
        while let Some(prev) = self.parent[end] {
            path.push(prev);
            end = prev;
        }
        path.reverse();
        path
    }
    // Least fixed point of target union AX(winning). The complement always
    // has a successor in the complement, yielding a concrete infinite lasso.
    fn eventual(&self, mut winning: Set, triggers: &Set) -> Option<Vec<usize>> {
        loop {
            let count = winning.len();
            for &i in &self.reachable {
                if self.edges[i].iter().all(|v| winning.contains(v)) {
                    winning.insert(i);
                }
            }
            if count == winning.len() {
                break;
            }
        }
        let mut i = *self
            .reachable
            .iter()
            .find(|i| triggers.contains(i) && !winning.contains(i))?;
        let mut path = self.path(i);
        let mut seen = Set::new();
        while seen.insert(i) {
            i = *self.edges[i].iter().find(|v| !winning.contains(v)).unwrap();
            path.push(i);
        }
        Some(path)
    }
}
impl Parser<'_> {
    fn state_formula(&mut self, g: &Graph, min: u8) -> R<Set> {
        self.enter()?;
        let mut states = if self.eat("!") {
            let sub = self.state_formula(g, 4)?;
            (0..g.names.len()).filter(|i| !sub.contains(i)).collect()
        } else if self.eat("(") {
            let result = self.state_formula(g, 1)?;
            self.need(")")?;
            result
        } else if self.eat("true") {
            (0..g.names.len()).collect()
        } else if self.eat("false") {
            Set::new()
        } else {
            let at = self.i;
            let name = self.id()?;
            let result: Set = (0..g.names.len())
                .filter(|&i| g.names[i] == name || g.flags[i].contains(name))
                .collect();
            if result.is_empty() {
                return Err(self.at(at, "E330", "未知状态或标志，请在 state 中声明"));
            }
            result
        };
        loop {
            let prec = match self.peek() {
                "implies" => 1,
                "||" => 2,
                "&&" => 3,
                _ => break,
            };
            if prec < min {
                break;
            }
            self.i += 1;
            let rhs = self.state_formula(g, prec + 1)?;
            match prec {
                1 => {
                    states = (0..g.names.len())
                        .filter(|i| !states.contains(i) || rhs.contains(i))
                        .collect()
                }
                2 => states.extend(rhs),
                _ => states.retain(|i| rhs.contains(i)),
            }
        }
        self.depth -= 1;
        Ok(states)
    }
    pub(super) fn model(&mut self, checking_edges: bool) -> R<Vec<Vec<usize>>> {
        let name = self.id()?;
        if self.eat("implements") {
            let at = self.i;
            self.id()?;
            if !checking_edges
                && !self
                    .out
                    .checks
                    .iter()
                    .any(|c| c["transitionOffset"] == self.t[at].1)
            {
                return Err(self.at(at, "E333", "状态转移函数未验证"));
            }
        }
        self.need("{")?;
        let mut initial = None;
        let mut names = vec![];
        let mut flags = vec![];
        while self.eat("state") {
            let state = self.id()?;
            if names.contains(&state) || names.len() >= 4096 {
                return Err(self.err("E330", "状态重复或超过 4096 个状态"));
            }
            if self.eat("initial") && initial.replace(names.len()).is_some() {
                return Err(self.err("E330", "只允许一个初始状态"));
            }
            let mut labels = HashSet::new();
            if self.eat("{") {
                while !self.eat("}") {
                    labels.insert(self.id()?);
                    if !self.eat(",") {
                        self.need("}")?;
                        break;
                    }
                }
            }
            self.need(";")?;
            names.push(state);
            flags.push(labels);
        }
        let root = initial.ok_or_else(|| self.err("E330", "需要 state 名称 initial;"))?;
        if flags
            .iter()
            .any(|row| names.iter().any(|n| row.contains(n)))
        {
            return Err(self.err("E330", "标志与状态不能同名"));
        }
        let mut edges = vec![vec![]; names.len()];
        while self.eat("transition") {
            let resolve = |n: &str| names.iter().position(|s| *s == n);
            let from = resolve(self.id()?).ok_or_else(|| self.err("E330", "未知起点"))?;
            self.need("-")?;
            self.need(">")?;
            let to = resolve(self.id()?).ok_or_else(|| self.err("E330", "未知终点"))?;
            self.need(";")?;
            edges[from].push(to);
        }
        for (i, row) in edges.iter_mut().enumerate() {
            if row.is_empty() {
                row.push(i);
            }
        }
        let mut parent = vec![None; names.len()];
        let mut reachable = vec![];
        let mut queue = VecDeque::from([root]);
        while let Some(i) = queue.pop_front() {
            reachable.push(i);
            for &next in &edges[i] {
                if next != root && parent[next].is_none() {
                    parent[next] = Some(i);
                    queue.push_back(next);
                }
            }
        }
        let g = Graph {
            names,
            flags,
            edges,
            parent,
            reachable,
        };
        if self.peek() != "prove" {
            return Err(self.err("E330", "模型需要至少一条 prove 属性"));
        }
        while self.eat("prove") {
            let at = self.i;
            let kind = self.id()?;
            self.need("{")?;
            let condition = self.state_formula(&g, if kind == "always" { 1 } else { 2 })?;
            let bad = match kind {
                "always" => g
                    .reachable
                    .iter()
                    .find(|i| !condition.contains(i))
                    .map(|&i| g.path(i)),
                "eventually" | "next" => {
                    let (trigger, target) = if self.eat("implies") {
                        (condition, self.state_formula(&g, 1)?)
                    } else {
                        (Set::from([root]), condition)
                    };
                    if !g.reachable.iter().any(|i| trigger.contains(i)) {
                        return Err(self.at(at, "E332", "触发状态不可达，无法验证响应属性"));
                    }
                    if kind == "eventually" {
                        g.eventual(target, &trigger)
                    } else {
                        g.reachable
                            .iter()
                            .filter(|i| trigger.contains(i))
                            .find_map(|&i| {
                                g.edges[i].iter().find(|j| !target.contains(j)).map(|&j| {
                                    let mut p = g.path(i);
                                    p.push(j);
                                    p
                                })
                            })
                    }
                }
                _ => return Err(self.at(at, "E330", "需要 always、next 或 eventually")),
            };
            self.need(";")?;
            self.need("}")?;
            if let Some(path) = bad {
                let mut error = self.at(at, "E331", "存在违反时序属性的可达路径");
                if kind == "eventually"
                    && let Some(last) = path.last()
                {
                    error["loopStart"] =
                        json!(path[..path.len() - 1].iter().rposition(|v| v == last));
                }
                error["model"] = json!(name);
                error["property"] = json!(kind);
                error["trace"] = json!(path.iter().map(|&i| g.names[i]).collect::<Vec<_>>());
                return Err(error);
            }
            self.out.checks.push(json!({"model":name,"property":kind,"reachable":g.reachable.len(),"states":g.names.len(),"status":"proved"}));
        }
        self.need("}")?;
        Ok(g.edges)
    }
}
