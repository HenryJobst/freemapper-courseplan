// SPDX-License-Identifier: AGPL-3.0-or-later

//! Editing the forks and loops of a course (ADR 0139).
//!
//! A [`CourseKind::Forked`] course keeps its graph as nodes and splits (ADR 0138). The operations here change
//! that graph in a copy and hand the copy to core ([`VariationCourse::from_graph`]), which walks it the way
//! Purple Pen's reader does: a graph it refuses is an [`EditError::Fork`] and the event stays as it was. An
//! individual course becomes a forked one with its first fork or loop, and a forked course becomes an
//! individual one again when its last split goes.
//!
//! `after` counts stops along the course as it runs through the first branch of every fork, with the start
//! as 0: `after = 0` places the new fork or loop directly behind the start, `after = 2` behind the second
//! control. The fork or loop ends at the stop that follows.

use std::collections::{HashMap, HashSet};

use freemapper_course::variation::VariationCourse;
use freemapper_courseplan_model::{
    ControlCode, ControlKind, CourseControl, CourseKind, Event, ForkKind, ForkNode, ForkSplit,
};

use crate::edit::{EditError, apply, course_mut, not_found};
use crate::ppen_export::forks::{core_graph, model_graph};

/// What an edit made of the course.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ForkChange {
    /// The kind the course has now: `"forked"`, or `"individual"` after its last split went.
    pub kind: &'static str,
    /// How many different courses the graph gives; `None` for an individual course.
    pub variations: Option<u64>,
    /// The number of forks and loops left.
    pub splits: usize,
    /// The course was an individual one and held data of its stops (bends, gaps, number placements, flagging,
    /// map exchange marks, text lines) that a forked course does not keep.
    pub stop_data_dropped: bool,
}

/// A fork or loop as the lists show it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SplitView {
    /// `"fork"` or `"loop"`.
    pub kind: &'static str,
    /// The controls of each branch of a fork, or of each body of a loop, in the order the edit operations
    /// number them.
    pub branches: Vec<Vec<ControlCode>>,
}

/// The forks and loops of a course with the controls of their branches, in the order of `splits`.
pub fn split_views(nodes: &[ForkNode], splits: &[ForkSplit]) -> Vec<SplitView> {
    let g = Graph {
        nodes: nodes.to_vec(),
        splits: splits.to_vec(),
    };
    splits
        .iter()
        .map(|s| {
            let skip = usize::from(s.kind == ForkKind::Loop);
            SplitView {
                kind: if skip == 1 { "loop" } else { "fork" },
                branches: s.members[skip.min(s.members.len())..]
                    .iter()
                    .map(|&m| {
                        chain(&g, m, s.end)
                            .into_iter()
                            .map(|i| nodes[i].control.clone())
                            .collect()
                    })
                    .collect(),
            }
        })
        .collect()
}

#[derive(Clone)]
struct Graph {
    nodes: Vec<ForkNode>,
    splits: Vec<ForkSplit>,
}

/// Adds a fork behind the stop `after`: `branches` are the controls of each branch, at least two branches of
/// at least one control. The branches meet again at the stop that follows `after`.
///
/// # Errors
/// [`EditError::ForkTooFewBranches`], [`EditError::ForkEmptyBranch`], [`EditError::NotFound`] for an unknown
/// course or control, [`EditError::BadIndex`] when no stop follows `after`, [`EditError::Fork`] when core
/// refuses the graph, and the errors of the course kind.
pub fn fork_add(
    event: &mut Event,
    course: &str,
    after: usize,
    branches: Vec<Vec<ControlCode>>,
) -> Result<ForkChange, EditError> {
    if branches.len() < 2 {
        return Err(EditError::ForkTooFewBranches);
    }
    if branches.iter().any(Vec::is_empty) {
        return Err(EditError::ForkEmptyBranch);
    }
    apply(event, |e| {
        for code in branches.iter().flatten() {
            check_control(e, code)?;
        }
        let (mut g, dropped) = take_graph(e, course)?;
        let join = join_after(&g, course, after)?;
        let from = path(&g)[after];
        let members: Vec<usize> = branches
            .iter()
            .map(|b| append_chain(&mut g, b, join))
            .collect();
        g.nodes[from].next = Some(members[0]);
        g.splits.push(ForkSplit {
            kind: ForkKind::Fork,
            end: join,
            members,
        });
        put_graph(e, course, g, dropped)
    })
}

/// Adds a loop in front of the stop that follows `after`: the runners run `body` any number of times and then
/// leave at that stop.
///
/// # Errors
/// As [`fork_add`], with [`EditError::ForkEmptyBranch`] for an empty body.
pub fn loop_add(
    event: &mut Event,
    course: &str,
    after: usize,
    body: Vec<ControlCode>,
) -> Result<ForkChange, EditError> {
    if body.is_empty() {
        return Err(EditError::ForkEmptyBranch);
    }
    apply(event, |e| {
        for code in &body {
            check_control(e, code)?;
        }
        let (mut g, dropped) = take_graph(e, course)?;
        let exit = join_after(&g, course, after)?;
        let first = append_chain(&mut g, &body, exit);
        g.splits.push(ForkSplit {
            kind: ForkKind::Loop,
            end: exit,
            members: vec![exit, first],
        });
        put_graph(e, course, g, dropped)
    })
}

/// Replaces the controls of one branch. `split` counts the forks and loops of the course from 0 in the order
/// of `list courses` (`splits`), `branch` the branches of a fork from 0, and the bodies of a loop from 0.
///
/// # Errors
/// [`EditError::NotForked`] for a course without forks, [`EditError::NoSuchSplit`], [`EditError::NoSuchBranch`],
/// [`EditError::ForkNested`] for a branch that holds a fork or loop of its own, [`EditError::ForkEmptyBranch`],
/// [`EditError::Fork`].
pub fn branch_set(
    event: &mut Event,
    course: &str,
    split: usize,
    branch: usize,
    controls: Vec<ControlCode>,
) -> Result<ForkChange, EditError> {
    if controls.is_empty() {
        return Err(EditError::ForkEmptyBranch);
    }
    apply(event, |e| {
        for code in &controls {
            check_control(e, code)?;
        }
        let (mut g, dropped) = existing_graph(e, course)?;
        let s = g
            .splits
            .get(split)
            .ok_or_else(|| EditError::NoSuchSplit {
                course: course.to_owned(),
                split,
            })?
            .clone();
        // The members of a loop are its exit and then its bodies.
        let at = branch + usize::from(s.kind == ForkKind::Loop);
        let member = s
            .members
            .get(at)
            .copied()
            .filter(|_| branch < s.members.len() - usize::from(s.kind == ForkKind::Loop))
            .ok_or_else(|| EditError::NoSuchBranch {
                course: course.to_owned(),
                split,
                branch,
            })?;
        let old = chain(&g, member, s.end);
        refuse_nested(&g, course, split, &old)?;
        let first = append_chain(&mut g, &controls, s.end);
        for n in &mut g.nodes {
            if n.next == Some(member) {
                n.next = Some(first);
            }
        }
        g.splits[split].members[at] = first;
        remove_nodes(&mut g, &old.into_iter().collect(), None);
        put_graph(e, course, g, dropped)
    })
}

/// Removes a fork or loop. A fork keeps its first branch on the course, a loop its exit; the other branches
/// and bodies go. The course is an individual one again when no split is left.
///
/// # Errors
/// [`EditError::NotForked`], [`EditError::NoSuchSplit`], [`EditError::ForkNested`], [`EditError::Fork`].
pub fn split_remove(
    event: &mut Event,
    course: &str,
    split: usize,
) -> Result<ForkChange, EditError> {
    apply(event, |e| {
        let (mut g, dropped) = existing_graph(e, course)?;
        let s = g
            .splits
            .get(split)
            .ok_or_else(|| EditError::NoSuchSplit {
                course: course.to_owned(),
                split,
            })?
            .clone();
        let mut gone = HashSet::new();
        for &member in &s.members[1..] {
            let c = chain(&g, member, s.end);
            refuse_nested(&g, course, split, &c)?;
            gone.extend(c);
        }
        remove_nodes(&mut g, &gone, Some(split));
        put_graph(e, course, g, dropped)
    })
}

fn check_control(e: &Event, code: &ControlCode) -> Result<(), EditError> {
    match e.controls.iter().find(|c| &c.code == code) {
        None => Err(not_found("control", code.0.clone())),
        Some(c) if c.kind == ControlKind::MapIssue => Err(EditError::BadStopKind {
            code: code.0.clone(),
        }),
        Some(_) => Ok(()),
    }
}

/// The graph of a course that has one already.
fn existing_graph(e: &mut Event, name: &str) -> Result<(Graph, bool), EditError> {
    let course = course_mut(e, name)?;
    match &course.kind {
        CourseKind::Forked { .. } => take_graph(e, name),
        _ => Err(EditError::NotForked {
            course: name.to_owned(),
        }),
    }
}

/// The graph of the course: its own for a forked course, the chain from start to finish for an individual one.
/// The flag tells that the individual course held data of its stops that the graph cannot keep.
fn take_graph(e: &mut Event, name: &str) -> Result<(Graph, bool), EditError> {
    let course = course_mut(e, name)?;
    match &course.kind {
        CourseKind::Forked { nodes, splits, .. } => Ok((
            Graph {
                nodes: nodes.clone(),
                splits: splits.clone(),
            },
            false,
        )),
        CourseKind::Individual { controls } => {
            if course.map_issue.is_some() {
                return Err(EditError::ForkIssuePoint {
                    course: name.to_owned(),
                });
            }
            let dropped = controls.iter().any(holds_stop_data)
                || !course.start_bends.is_empty()
                || course.start_taped
                || course.start_flag_part.is_some()
                || !course.start_leg_gaps.is_empty()
                || !course.finish_circle_gaps.is_empty();
            let codes: Vec<&str> = std::iter::once(course.start.as_str())
                .chain(controls.iter().map(|c| c.code.0.as_str()))
                .chain(std::iter::once(course.finish.as_str()))
                .collect();
            let last = codes.len() - 1;
            let nodes = codes
                .iter()
                .enumerate()
                .map(|(i, code)| ForkNode {
                    cc: i as i64 + 1,
                    control: ControlCode((*code).to_owned()),
                    next: (i < last).then_some(i + 1),
                    split: None,
                })
                .collect();
            Ok((
                Graph {
                    nodes,
                    splits: Vec::new(),
                },
                dropped,
            ))
        }
        CourseKind::Score { .. } => Err(EditError::ScoreCourse {
            course: name.to_owned(),
        }),
        _ => Err(EditError::NotSupported {
            course: name.to_owned(),
        }),
    }
}

fn holds_stop_data(c: &CourseControl) -> bool {
    c.number.is_some()
        || !c.bends.is_empty()
        || c.taped
        || c.flag_part.is_some()
        || !c.circle_gaps.is_empty()
        || !c.leg_gaps.is_empty()
        || c.exchange
        || c.flip
        || c.sheet_before.is_some()
        || c.sheet_after.is_some()
}

/// The nodes along the course from its start, each fork through its first branch.
fn path(g: &Graph) -> Vec<usize> {
    let mut out = Vec::new();
    let mut seen = HashSet::new();
    let mut at = Some(0);
    while let Some(i) = at.filter(|i| seen.insert(*i)) {
        out.push(i);
        at = g.nodes[i].next;
    }
    out
}

/// The node behind stop `after` of the path.
fn join_after(g: &Graph, course: &str, after: usize) -> Result<usize, EditError> {
    path(g)
        .get(after + 1)
        .copied()
        .ok_or_else(|| EditError::BadIndex {
            course: course.to_owned(),
            index: after,
        })
}

/// Adds nodes for `codes` that run into `next` and returns the first one.
fn append_chain(g: &mut Graph, codes: &[ControlCode], next: usize) -> usize {
    let first = g.nodes.len();
    let last = g.nodes.iter().map(|n| n.cc).max().unwrap_or(0);
    for (i, code) in codes.iter().enumerate() {
        let cc = last + 1 + i as i64;
        g.nodes.push(ForkNode {
            cc,
            control: code.clone(),
            next: Some(if i + 1 < codes.len() {
                first + i + 1
            } else {
                next
            }),
            split: None,
        });
    }
    first
}

/// The nodes from `from` along `next` up to `end`, which is not part of it.
fn chain(g: &Graph, from: usize, end: usize) -> Vec<usize> {
    let mut out = Vec::new();
    let mut at = Some(from);
    while let Some(i) = at.filter(|i| *i != end && !out.contains(i)) {
        out.push(i);
        at = g.nodes[i].next;
    }
    out
}

/// A branch that holds the member or the end of another fork or loop cannot be replaced or removed with its
/// own, because that other split would lose its nodes.
fn refuse_nested(g: &Graph, course: &str, own: usize, chain: &[usize]) -> Result<(), EditError> {
    let nested = g.splits.iter().enumerate().any(|(i, s)| {
        i != own && (chain.contains(&s.end) || s.members.iter().any(|m| chain.contains(m)))
    });
    if nested {
        return Err(EditError::ForkNested {
            course: course.to_owned(),
        });
    }
    Ok(())
}

/// Deletes the nodes in `gone` and, when given, the split `drop`, and renumbers the indices.
fn remove_nodes(g: &mut Graph, gone: &HashSet<usize>, drop: Option<usize>) {
    let mut map = HashMap::new();
    let mut kept = 0;
    for i in 0..g.nodes.len() {
        if !gone.contains(&i) {
            map.insert(i, kept);
            kept += 1;
        }
    }
    let nodes = std::mem::take(&mut g.nodes);
    g.nodes = nodes
        .into_iter()
        .enumerate()
        .filter(|(i, _)| !gone.contains(i))
        .map(|(_, mut n)| {
            n.next = n.next.and_then(|i| map.get(&i).copied());
            n.split = None;
            n
        })
        .collect();
    let splits = std::mem::take(&mut g.splits);
    g.splits = splits
        .into_iter()
        .enumerate()
        .filter(|(i, _)| Some(*i) != drop)
        .map(|(_, mut s)| {
            s.end = map.get(&s.end).copied().unwrap_or(0);
            s.members = s
                .members
                .iter()
                .filter_map(|m| map.get(m).copied())
                .collect();
            s
        })
        .collect();
}

/// Lets core walk the graph and puts the result into the course.
fn put_graph(
    e: &mut Event,
    name: &str,
    g: Graph,
    stop_data_dropped: bool,
) -> Result<ForkChange, EditError> {
    let mut ids: HashMap<String, i64> = HashMap::new();
    let (nodes, splits) = core_graph(&g.nodes, &g.splits, None, &mut |code| {
        let next = ids.len() as i64 + 1;
        *ids.entry(code.to_owned()).or_insert(next)
    });
    let walked =
        VariationCourse::from_graph(name, nodes, splits).map_err(|source| EditError::Fork {
            course: name.to_owned(),
            source,
        })?;
    let (nodes, splits, variations) = model_graph(&walked);
    let course = course_mut(e, name)?;
    if splits.is_empty() {
        // The last split went: the nodes run from the start to the finish.
        let mut codes = Vec::new();
        let mut at = Some(0);
        while let Some(i) = at {
            codes.push(nodes[i].control.clone());
            at = nodes[i].next;
        }
        let inner = codes
            .get(1..codes.len().saturating_sub(1))
            .unwrap_or_default();
        course.kind = CourseKind::Individual {
            controls: inner.iter().cloned().map(CourseControl::new).collect(),
        };
        return Ok(ForkChange {
            kind: "individual",
            variations: None,
            splits: 0,
            stop_data_dropped,
        });
    }
    let count = splits.len();
    course.kind = CourseKind::Forked {
        variations,
        nodes,
        splits,
    };
    Ok(ForkChange {
        kind: "forked",
        variations: Some(variations),
        splits: count,
        stop_data_dropped,
    })
}
