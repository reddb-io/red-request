//! What the network Graph draws: its communities, how it is arranged and how much of it
//! fits. The web's `graph.ts`, number for number, so a network looks the same in both.
use super::explorer::compare;
use super::graph_communities::communities;
use crate::SeriesRole;
use gpui_kit::SharedString;
use serde_json::Value;
use std::collections::{HashMap, HashSet, VecDeque};
use std::f64::consts::TAU;
use std::sync::Arc;

/// A node's or an edge's color, always one of the system's.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum GraphColor {
    Series(SeriesRole),
    /// The color of an edge that has none of its own.
    Edge,
    Muted,
}

/// Something in the network.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GraphNode {
    pub id: SharedString,
    pub(super) label: Option<SharedString>,
    community: Option<SharedString>,
    color: Option<GraphColor>,
    size: Option<f64>,
    at: (Option<f64>, Option<f64>),
    pub(super) metadata: Option<Value>,
}

impl GraphNode {
    /// A node by an id of its own, which is also its name.
    pub fn new(id: impl Into<SharedString>) -> Self {
        Self { id: id.into(), ..Self::default() }
    }

    /// The name people read.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// The group it belongs to. When no node says, the graph finds the groups.
    pub fn community(mut self, community: impl Into<SharedString>) -> Self {
        self.community = Some(community.into());
        self
    }

    /// A color other than its community's.
    pub fn color(mut self, color: GraphColor) -> Self {
        self.color = Some(color);
        self
    }

    /// The radius, 8 unless given.
    pub fn size(mut self, size: f64) -> Self {
        self.size = Some(size);
        self
    }

    /// Where it starts, from -1 to 1 on both axes. It stays there in a graph without edges.
    pub fn at(mut self, x: f64, y: f64) -> Self {
        self.at = (Some(x), Some(y));
        self
    }

    /// The application's own data, which an interaction returns.
    pub fn metadata(mut self, metadata: impl Into<Value>) -> Self {
        self.metadata = Some(metadata.into());
        self
    }

    pub(super) fn name(&self) -> &SharedString {
        self.label.as_ref().unwrap_or(&self.id)
    }
}

/// A link between two nodes.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GraphEdge {
    pub source: SharedString,
    pub target: SharedString,
    pub(super) id: Option<SharedString>,
    pub(super) label: Option<SharedString>,
    weight: Option<f64>,
    color: Option<GraphColor>,
    pub(super) metadata: Option<Value>,
}

impl GraphEdge {
    /// A link from one node's id to another's.
    pub fn new(source: impl Into<SharedString>, target: impl Into<SharedString>) -> Self {
        Self { source: source.into(), target: target.into(), ..Self::default() }
    }

    /// Its id, or the one it takes from its place among the others.
    pub(super) fn key(&self, index: usize) -> SharedString {
        self.id.clone().unwrap_or_else(|| format!("{}→{}:{index}", self.source, self.target).into())
    }

    /// An id other than `source→target:index`.
    pub fn id(mut self, id: impl Into<SharedString>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// What the link means, shown while one of its ends has the focus.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// How strong it is, 1 unless given: a stronger link is thicker and shorter.
    pub fn weight(mut self, weight: f64) -> Self {
        self.weight = Some(weight);
        self
    }

    /// A color other than the usual edge's.
    pub fn color(mut self, color: GraphColor) -> Self {
        self.color = Some(color);
        self
    }

    /// The application's own data, which an interaction returns.
    pub fn metadata(mut self, metadata: impl Into<Value>) -> Self {
        self.metadata = Some(metadata.into());
        self
    }
}

/// A network: its nodes and the links between them.
#[derive(Clone, Debug, Default)]
pub struct GraphData {
    pub nodes: Arc<[GraphNode]>,
    pub edges: Arc<[GraphEdge]>,
    pub(super) summary: Option<SharedString>,
}

impl GraphData {
    /// Creates a network. Keep it between frames: the same one is not read again.
    pub fn new(nodes: impl Into<Arc<[GraphNode]>>, edges: impl Into<Arc<[GraphEdge]>>) -> Self {
        Self { nodes: nodes.into(), edges: edges.into(), summary: None }
    }

    /// What the application says about it, which GraphExplorer reads out after a query.
    pub fn summary(mut self, summary: impl Into<SharedString>) -> Self {
        self.summary = Some(summary.into());
        self
    }
}

impl PartialEq for GraphData {
    fn eq(&self, other: &Self) -> bool {
        self.summary == other.summary
            && (Arc::ptr_eq(&self.nodes, &other.nodes) || self.nodes == other.nodes)
            && (Arc::ptr_eq(&self.edges, &other.edges) || self.edges == other.edges)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub(super) struct Node {
    pub id: SharedString,
    pub label: SharedString,
    pub community: SharedString,
    /// The application named the community.
    pub explicit: bool,
    pub color: GraphColor,
    pub size: f64,
    pub x: f64,
    pub y: f64,
    pub metadata: Option<Value>,
    /// One of the nodes most paths go through.
    pub trunk: bool,
    pub rank: Option<usize>,
    /// The community this one node stands for.
    pub closed: Option<SharedString>,
    /// The root of the branch this one node stands for.
    pub branch: Option<SharedString>,
}

#[derive(Clone, Debug, PartialEq)]
pub(super) struct Edge {
    pub id: SharedString,
    pub source: usize,
    pub target: usize,
    pub label: Option<SharedString>,
    pub weight: f64,
    pub color: GraphColor,
    pub metadata: Option<Value>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct Network {
    pub nodes: Vec<Node>,
    pub edges: Arc<[Edge]>,
}

pub(super) const UNASSIGNED: &str = "unassigned";
const FOCUSED: f64 = 1.3;
const PULSE: f64 = 0.05;
const NEIGHBOUR: f64 = 1.12;
const REST: f64 = 0.9;
const NEIGHBOUR_LABELS: usize = 36;
const EDGE_LABEL: usize = 28;

fn series(index: usize) -> GraphColor {
    GraphColor::Series(SeriesRole::CATEGORICAL[index % SeriesRole::CATEGORICAL.len()])
}

fn finite(value: Option<f64>, fallback: f64) -> f64 {
    value.filter(|value| value.is_finite()).unwrap_or(fallback)
}

fn rounded(value: f64) -> f64 {
    (value * 1_000_000. + 0.5).floor() / 1_000_000.
}

/// `Math.hypot` of two, rounded as V8 rounds it: a crowded network magnifies the last digit.
fn hypot(x: f64, y: f64) -> f64 {
    let most = x.abs().max(y.abs());
    if most == 0. {
        return 0.;
    }
    ((x / most).powi(2) + (y / most).powi(2)).sqrt() * most
}

impl Network {
    /// `shapeGraphData`: every node with a name, a community, a color, a size and a place.
    pub fn new(nodes: &[GraphNode], edges: &[GraphEdge]) -> Result<Self, SharedString> {
        let mut places = HashMap::new();
        let mut groups: HashMap<&str, usize> = HashMap::new();
        for (index, node) in nodes.iter().enumerate() {
            if places.insert(node.id.clone(), index).is_some() {
                return Err(format!("Duplicate graph node: {}", node.id).into());
            }
            let next = groups.len();
            groups.entry(node.community.as_deref().unwrap_or(UNASSIGNED)).or_insert(next);
        }
        let shaped = nodes.iter().enumerate().map(|(index, node)| {
            let angle = index as f64 / nodes.len() as f64 * std::f64::consts::PI * 2.;
            let community = node.community.clone().unwrap_or(UNASSIGNED.into());
            Node {
                id: node.id.clone(),
                label: node.name().clone(),
                color: node.color.unwrap_or(series(groups[community.as_ref()])),
                community,
                explicit: node.community.is_some(),
                size: finite(node.size, 8.).max(1.),
                x: rounded(finite(node.at.0, angle.cos())),
                y: rounded(finite(node.at.1, angle.sin())),
                metadata: node.metadata.clone(),
                trunk: false,
                rank: None,
                closed: None,
                branch: None,
            }
        });
        let mut seen = HashSet::new();
        let links = edges.iter().enumerate().map(|(index, edge)| {
            let (Some(&source), Some(&target)) = (places.get(&edge.source), places.get(&edge.target)) else {
                return Err(format!("Graph edge {}→{} references an unknown node.", edge.source, edge.target).into());
            };
            let id = edge.key(index);
            if !seen.insert(id.clone()) {
                return Err(format!("Duplicate graph edge: {id}").into());
            }
            Ok(Edge {
                id,
                source,
                target,
                label: edge.label.clone(),
                weight: finite(edge.weight, 1.).max(0.),
                color: edge.color.unwrap_or(GraphColor::Edge),
                metadata: edge.metadata.clone(),
            })
        });
        let edges = links.collect::<Result<Vec<_>, SharedString>>()?;
        Ok(Self { nodes: shaped.collect(), edges: edges.into() })
    }

    pub fn place(&self, id: &str) -> Option<usize> {
        self.nodes.iter().position(|node| node.id == id)
    }

    /// `detectGraphCommunities`: finds the groups when the application names none.
    pub fn grouped(mut self, seed: i64) -> Self {
        let links: Vec<_> = self.edges.iter().filter(|edge| edge.source != edge.target).collect();
        if self.nodes.len() < 2 || links.is_empty() || self.nodes.iter().any(|node| node.explicit) {
            return self;
        }
        let links: Vec<_> = links.iter().map(|edge| (edge.source, edge.target, edge.weight)).collect();
        let found = communities(self.nodes.len(), &links, &mut Random::new(seed));
        let mut order = Vec::new();
        for (node, community) in self.nodes.iter_mut().zip(found) {
            let index = order.iter().position(|each| *each == community).unwrap_or_else(|| {
                order.push(community);
                order.len() - 1
            });
            node.community = format!("community-{}", index + 1).into();
            // The web colors a node by how many groups it has met so far.
            node.color = series(order.len() - 1);
        }
        self
    }

    /// `groupGraphCommunities`: the groups in the order they first appear.
    pub fn communities(&self) -> Vec<Community> {
        let mut found: Vec<Community> = Vec::new();
        for (index, node) in self.nodes.iter().enumerate() {
            match found.iter_mut().find(|group| group.id == node.community) {
                Some(group) => group.members.push(index),
                None => found.push(Community {
                    id: node.community.clone(),
                    label: if node.community == UNASSIGNED { "Unassigned".into() } else { node.community.clone() },
                    color: node.color,
                    members: vec![index],
                }),
            }
        }
        found
    }

    /// `collapseGraphCommunities`: one node, sized by its members, for each closed community.
    pub fn close(self, closed: &[SharedString]) -> Self {
        let groups: Vec<_> = self.communities().into_iter().filter(|group| closed.contains(&group.id)).collect();
        if groups.is_empty() {
            return self;
        }
        let extra = groups.iter().map(|group| {
            let count = group.members.len() as f64;
            let mean = |axis: fn(&Node) -> f64| {
                rounded(group.members.iter().map(|&index| axis(&self.nodes[index])).fold(0., |sum, each| sum + each) / count)
            };
            Node {
                id: format!("__graph-community__:{}", encoded(&group.id)).into(),
                label: format!("{} ({})", group.label, group.members.len()).into(),
                community: group.id.clone(),
                explicit: true,
                color: group.color,
                size: 12. + count.sqrt() * 4.,
                x: mean(|node| node.x),
                y: mean(|node| node.y),
                metadata: None,
                trunk: false,
                rank: None,
                closed: Some(group.id.clone()),
                branch: None,
            }
        });
        let extra = extra.collect();
        let mut instead = vec![None; self.nodes.len()];
        for (index, group) in groups.iter().enumerate() {
            for &member in &group.members {
                instead[member] = Some(index);
            }
        }
        self.replace(&instead, extra, false)
    }

    /// The nodes that stay, then the ones that stand for the rest, with the edges between them.
    fn replace(&self, instead: &[Option<usize>], extra: Vec<Node>, once: bool) -> Self {
        let mut nodes = Vec::new();
        let mut places = vec![0; self.nodes.len()];
        for (index, node) in self.nodes.iter().enumerate().filter(|(index, _)| instead[*index].is_none()) {
            places[index] = nodes.len();
            nodes.push(node.clone());
        }
        for (index, instead) in instead.iter().enumerate() {
            if let Some(instead) = instead {
                places[index] = nodes.len() + instead;
            }
        }
        nodes.extend(extra);
        let mut seen = HashSet::new();
        let edges = self.edges.iter().filter_map(|edge| {
            let (source, target) = (places[edge.source], places[edge.target]);
            let kept = source != target && (!once || seen.insert((source.min(target), source.max(target))));
            kept.then(|| Edge { source, target, ..edge.clone() })
        });
        Self { nodes, edges: edges.collect() }
    }

    /// `filterGraphBackbone`: the edges that matter to at least one of their ends.
    fn backbone(&self) -> Vec<Edge> {
        let mut ends = vec![(0_i32, 0.); self.nodes.len()];
        for edge in self.edges.iter().filter(|edge| edge.source != edge.target && edge.weight > 0.) {
            for end in [edge.source, edge.target] {
                ends[end].0 += 1;
                ends[end].1 += edge.weight;
            }
        }
        let significance = |node: usize, weight: f64| match ends[node] {
            (..=1, _) => 0.,
            (_, total) if total <= 0. => 1.,
            (degree, total) => (1. - weight / total).max(0.).powi(degree - 1),
        };
        let kept = |edge: &&Edge| {
            significance(edge.source, edge.weight).min(significance(edge.target, edge.weight)) < 0.5
        };
        self.edges.iter().filter(kept).cloned().collect()
    }

    /// `rankGraphByBetweenness`: the nodes by how many shortest paths go through them.
    fn ranking(&self, edges: &[Edge], seed: i64) -> Vec<usize> {
        let count = self.nodes.len();
        let mut neighbours = vec![Vec::new(); count];
        let mut met = HashSet::new();
        for edge in edges.iter().filter(|edge| edge.source != edge.target) {
            for (from, to) in [(edge.source, edge.target), (edge.target, edge.source)] {
                if met.insert((from, to)) {
                    neighbours[from].push(to);
                }
            }
        }
        let samples = if count <= 128 { count } else { ((count as f64).sqrt().ceil() as usize).max(32).min(count) };
        let mut sources: Vec<usize> = (0..count).collect();
        let mut random = Random::new(seed);
        for index in (1..count).rev() {
            sources.swap(index, random.below(index + 1));
        }
        let mut scores = vec![0.; count];
        for &source in &sources[..samples] {
            let (mut order, mut before) = (Vec::new(), vec![Vec::new(); count]);
            let (mut paths, mut distance) = (vec![0.; count], vec![-1_i32; count]);
            (paths[source], distance[source]) = (1., 0);
            let mut queue = VecDeque::from([source]);
            while let Some(node) = queue.pop_front() {
                order.push(node);
                for &next in &neighbours[node] {
                    if distance[next] < 0 {
                        distance[next] = distance[node] + 1;
                        queue.push_back(next);
                    }
                    if distance[next] == distance[node] + 1 {
                        paths[next] += paths[node];
                        before[next].push(node);
                    }
                }
            }
            let mut owed = vec![0.; count];
            for &node in order.iter().rev() {
                for &previous in &before[node] {
                    owed[previous] += paths[previous] / paths[node] * (1. + owed[node]);
                }
                if node != source {
                    scores[node] += owed[node];
                }
            }
        }
        let scale = if samples == 0 { 0. } else { count as f64 / (samples as f64 * 2.) };
        let scores: Vec<f64> = scores.iter().map(|score| rounded(score * scale)).collect();
        let mut strength = vec![0.; count];
        for edge in edges {
            strength[edge.source] += edge.weight;
            strength[edge.target] += edge.weight;
        }
        let mut ranked: Vec<usize> = (0..count).collect();
        ranked.sort_by(|&a, &b| {
            let numbers = scores[b].total_cmp(&scores[a]).then(strength[b].total_cmp(&strength[a]));
            numbers.then_with(|| compare(&self.nodes[a].id, &self.nodes[b].id))
        });
        ranked
    }

    /// `layoutGraphByCentrality`: each of the main nodes on a ring, its branches around it.
    fn by_centrality(self, seed: i64, hubs: Option<usize>) -> (Self, Forest) {
        let mut data = self.grouped(seed);
        let ranking = data.ranking(&data.backbone(), seed);
        let trunks = ranking[..data.communities().len().min(ranking.len())].to_vec();
        for (rank, &index) in trunks.iter().enumerate() {
            let node = &mut data.nodes[index];
            (node.trunk, node.rank) = (true, Some(rank));
            node.size = rounded(node.size * (1.08 + 0.12 * (1. - rank as f64 / trunks.len().max(1) as f64)));
        }
        let hubs = match hubs {
            None => trunks,
            Some(count) => ranking[..count.clamp(1, ranking.len())].to_vec(),
        };
        let forest = Forest::new(&data, &hubs, seed);
        let ring = if hubs.len() == 1 { 0. } else { 0.64 };
        let turn = stable(seed, "hubs") * TAU;
        let orbit = if hubs.len() == 1 { 0.82 } else { (0.56 / (hubs.len() as f64).sqrt()).min(0.3) };
        for (index, &hub) in hubs.iter().enumerate() {
            let angle = turn + index as f64 / hubs.len() as f64 * TAU;
            let centre = (rounded(angle.cos() * ring), rounded(angle.sin() * ring));
            (data.nodes[hub].x, data.nodes[hub].y) = centre;
            let mut order = vec![(hub, 0)];
            let mut at = 0;
            while let Some(&(node, depth)) = order.get(at) {
                order.extend(forest.children[node].iter().map(|&child| (child, depth + 1)));
                at += 1;
            }
            let mut leaves = HashMap::new();
            for &(node, _) in order.iter().rev() {
                let below = forest.children[node].iter().map(|child| leaves[child]).sum::<f64>();
                leaves.insert(node, if forest.children[node].is_empty() { 1. } else { below });
            }
            let deepest = order.iter().map(|(_, depth)| *depth).max().unwrap_or(0).max(1) as f64;
            let depths: HashMap<_, _> = order.into_iter().collect();
            let start = angle + stable(seed, &format!("branches:{}", data.nodes[hub].id)) * TAU;
            let mut pending = vec![(hub, start, start + TAU)];
            while let Some((node, start, end)) = pending.pop() {
                if node != hub {
                    let angle = (start + end) / 2.;
                    let radius = orbit * (0.3 + 0.7 * f64::from(depths[&node]) / deepest);
                    data.nodes[node].x = rounded(centre.0 + angle.cos() * radius);
                    data.nodes[node].y = rounded(centre.1 + angle.sin() * radius);
                }
                let children = &forest.children[node];
                let total = children.iter().map(|child| leaves[child]).sum::<f64>();
                let mut from = start;
                let first = pending.len();
                for child in children {
                    let span = if total == 0. { 0. } else { (end - start) * leaves[child] / total };
                    pending.push((*child, from, from + span));
                    from += span;
                }
                pending[first..].reverse();
            }
        }
        (data, forest)
    }

    fn adjacency(&self) -> Vec<Vec<usize>> {
        let mut found = vec![Vec::new(); self.nodes.len()];
        for edge in self.edges.iter().filter(|edge| edge.source != edge.target) {
            found[edge.source].push(edge.target);
            found[edge.target].push(edge.source);
        }
        found.iter_mut().for_each(|each| each.sort_unstable());
        found
    }

    /// The pairs whose distance the arrangement keeps: to a few spread-out nodes, and along each edge.
    fn pairs(&self, pivots: usize, random: &mut Random) -> Vec<Pair> {
        let count = self.nodes.len();
        let adjacency = self.adjacency();
        let mut chosen = Vec::new();
        let mut nearest = vec![f64::INFINITY; count];
        let mut next = random.below(count);
        while chosen.len() < pivots.min(count) {
            let distances = steps(&adjacency, next);
            for (nearest, &distance) in nearest.iter_mut().zip(&distances) {
                if distance >= 0 && f64::from(distance) < *nearest {
                    *nearest = f64::from(distance);
                }
            }
            chosen.push((next, distances));
            let rest = (0..count).filter(|node| chosen.iter().all(|(each, _)| each != node));
            let far = rest.fold(None, |far: Option<usize>, node| match far {
                Some(far) if nearest[node] <= nearest[far] => Some(far),
                _ => Some(node),
            });
            match far {
                Some(far) => next = far,
                None => break,
            }
        }
        let mut pairs = Vec::new();
        let mut seen = HashSet::new();
        let mut add = |a: usize, b: usize, target: f64| {
            let (left, right) = (a.min(b), a.max(b));
            if left != right && target > 0. && seen.insert((left, right)) {
                pairs.push(Pair { left, right, target, weight: 1. / (target * target) });
            }
        };
        for (pivot, distances) in &chosen {
            for (node, &distance) in distances.iter().enumerate() {
                add(*pivot, node, f64::from(distance));
            }
        }
        for edge in self.edges.iter() {
            add(edge.source, edge.target, 1.);
        }
        pairs
    }

    /// The same nodes around the middle, filling most of -1 to 1.
    fn positioned(&self, x: &[f64], y: &[f64]) -> Self {
        let count = self.nodes.len() as f64;
        let mean = |values: &[f64]| values.iter().fold(0., |sum, value| sum + value) / count;
        let (centre_x, centre_y) = (mean(x), mean(y));
        let spread = |values: &[f64], centre: f64| values.iter().fold(0., |most: f64, value| most.max((value - centre).abs()));
        let extent = spread(x, centre_x).max(spread(y, centre_y));
        let scale = if extent > 1e-12 { 0.92 / extent } else { 1. };
        let mut data = self.clone();
        for (node, (x, y)) in data.nodes.iter_mut().zip(x.iter().zip(y)) {
            (node.x, node.y) = ((x - centre_x) * scale, (y - centre_y) * scale);
        }
        data
    }

    /// `layoutGraphBySparseStress`: linked nodes near each other, the rest as far as their steps.
    pub fn arrange(self, seed: i64, hubs: Option<usize>, field: Field) -> (Self, Forest) {
        const EPOCHS: usize = 24;
        let count = self.nodes.len();
        if count < 2 || self.edges.is_empty() {
            let forest = Forest { parent: vec![None; count], children: vec![Vec::new(); count] };
            return (self, forest);
        }
        let mut random = Random::new(seed);
        let mut pairs = self.pairs(((count as f64).sqrt().ceil() as usize).clamp(1, 32.min(count)), &mut random);
        let sizes: Vec<_> = self.nodes.iter().map(|node| (footprint(node), node.size)).collect();
        let (initial, forest) = self.by_centrality(seed, hubs);
        let (span_x, span_y) = field.spans(1.);
        if !pairs.is_empty() {
            let mut each = 0.;
            for pair in &pairs {
                let (a, b) = (&initial.nodes[pair.left], &initial.nodes[pair.right]);
                each += hypot((a.x - b.x) / 2. * span_x, (a.y - b.y) / 2. * span_y) / pair.target;
            }
            let each = (each / pairs.len() as f64).max(1e-6);
            for pair in &mut pairs {
                let (a, b) = (sizes[pair.left], sizes[pair.right]);
                pair.target = pair.target.max((a.0 + b.0 + gap(a.1, b.1, field.margin)) / each);
            }
        }
        let mut x: Vec<f64> = initial.nodes.iter().map(|node| node.x).collect();
        let mut y: Vec<f64> = initial.nodes.iter().map(|node| node.y).collect();
        let most = pairs.iter().fold(1., |most: f64, pair| most.max(pair.target));
        let (most, least) = (most * most, 0.01);
        for epoch in 0..EPOCHS {
            for index in (1..pairs.len()).rev() {
                pairs.swap(index, random.below(index + 1));
            }
            let eta = most * f64::powf(least / most, epoch as f64 / (EPOCHS - 1) as f64);
            for pair in &pairs {
                let (left, right) = (pair.left, pair.right);
                let (mut dx, mut dy) = (x[left] - x[right], y[left] - y[right]);
                let mut distance = hypot(dx, dy);
                if distance < 1e-9 {
                    let angle = stable(seed, &format!("{left}:{right}")) * TAU;
                    (dx, dy, distance) = (angle.cos() * 1e-6, angle.sin() * 1e-6, 1e-6);
                }
                let movement = (eta * pair.weight).min(1.) * (distance - pair.target) / (2. * distance);
                let (by_x, by_y) = (dx * movement, dy * movement);
                x[left] -= by_x;
                y[left] -= by_y;
                x[right] += by_x;
                y[right] += by_y;
            }
        }
        let mut result = initial.positioned(&x, &y);
        if count <= 200 && initial.edges.len() <= 400 {
            let limit = initial.crossings();
            if result.crossings() > limit {
                let (mut best, mut stress) = (initial.clone(), initial.stress());
                for progress in [0.875, 0.75, 0.625, 0.5, 0.375, 0.25, 0.125] {
                    let mix = |axis: fn(&Node) -> f64| -> Vec<f64> {
                        let ends = initial.nodes.iter().zip(&result.nodes);
                        ends.map(|(from, to)| axis(from) * (1. - progress) + axis(to) * progress).collect()
                    };
                    let mixed = initial.positioned(&mix(|node| node.x), &mix(|node| node.y));
                    if mixed.crossings() <= limit && mixed.stress() < stress {
                        stress = mixed.stress();
                        best = mixed;
                    }
                }
                result = best;
            }
        }
        result.fit(field);
        result.separate(field);
        (result, forest)
    }

    /// `countGraphEdgeCrossings`.
    fn crossings(&self) -> usize {
        type Point = (f64, f64);
        let side = |a: Point, b: Point, c: Point| (b.0 - a.0) * (c.1 - a.1) - (b.1 - a.1) * (c.0 - a.0);
        let at = |index: usize| (self.nodes[index].x, self.nodes[index].y);
        let lines: Vec<_> = self.edges.iter().map(|edge| (at(edge.source), at(edge.target))).collect();
        let mut count = 0;
        for (index, &(a, b)) in lines.iter().enumerate() {
            for &(c, d) in &lines[index + 1..] {
                let shared = a == c || a == d || b == c || b == d;
                let crossed = side(a, b, c) * side(a, b, d) < 0. && side(c, d, a) * side(c, d, b) < 0.;
                count += usize::from(!shared && crossed);
            }
        }
        count
    }

    /// `graphNormalizedStress`: how far the distances are from the steps they stand for.
    fn stress(&self) -> f64 {
        let adjacency = self.adjacency();
        let (mut layout, mut both, mut target) = (0., 0., 0.);
        for (index, from) in self.nodes.iter().enumerate() {
            let distances = steps(&adjacency, index);
            for (to, &wanted) in self.nodes.iter().zip(&distances).skip(index + 1).filter(|(_, wanted)| **wanted > 0) {
                let wanted = f64::from(wanted);
                let distance = hypot(from.x - to.x, from.y - to.y);
                let weight = 1. / (wanted * wanted);
                layout += weight * distance * distance;
                both += weight * distance * wanted;
                target += weight * wanted * wanted;
            }
        }
        match (target, layout) {
            (0., _) => 0.,
            (_, 0.) => 1.,
            _ => rounded(((target - both * both / layout).max(0.) / target).sqrt()),
        }
    }

    /// `fitGraphToViewport`: the cloud in the middle, as large as its circles and names allow.
    fn fit(&mut self, field: Field) {
        let (span_x, span_y) = field.spans(1.);
        let most = self.nodes.iter().map(footprint).fold(f64::MIN, f64::max) + 3.;
        let room = |span: f64| (2. - most * 4. / span).max(0.);
        let ends = |axis: fn(&Node) -> f64| {
            let values = self.nodes.iter().map(axis);
            values.fold((f64::INFINITY, f64::NEG_INFINITY), |(least, most), each| (least.min(each), most.max(each)))
        };
        let (x, y) = (ends(|node| node.x), ends(|node| node.y));
        let scale = (room(span_x) / (x.1 - x.0).max(1e-12)).min(room(span_y) / (y.1 - y.0).max(1e-12));
        for node in &mut self.nodes {
            node.x = (node.x - (x.0 + x.1) / 2.) * scale;
            node.y = (node.y - (y.0 + y.1) / 2.) * scale;
        }
    }

    /// `removeGraphNodeOverlaps`: pushes circles and names apart, or onto a grid when they are many.
    fn separate(&mut self, field: Field) {
        let (span_x, span_y) = field.spans(1.);
        let feet: Vec<f64> = self.nodes.iter().map(footprint).collect();
        let sizes: Vec<f64> = self.nodes.iter().map(|node| node.size).collect();
        let mut x: Vec<f64> = self.nodes.iter().map(|node| node.x * span_x / 2.).collect();
        let mut y: Vec<f64> = self.nodes.iter().map(|node| node.y * span_y / 2.).collect();
        let count = self.nodes.len();
        let required = |a: usize, b: usize| feet[a] + feet[b] + gap(sizes[a], sizes[b], field.margin);
        let mut crowded = count > 200;
        if !crowded {
            for _ in 0..64 {
                let mut moved = false;
                for left in 0..count {
                    for right in left + 1..count {
                        let (mut dx, mut dy) = (x[left] - x[right], y[left] - y[right]);
                        let mut distance = hypot(dx, dy);
                        let required = required(left, right);
                        if distance + 1e-6 >= required {
                            continue;
                        }
                        if distance < 1e-9 {
                            let angle = stable(0, &format!("{left}:{right}")) * TAU;
                            (dx, dy, distance) = (angle.cos(), angle.sin(), 1.);
                        }
                        let movement = (required - distance + 1e-6) / (2. * distance);
                        x[left] += dx * movement;
                        y[left] += dy * movement;
                        x[right] -= dx * movement;
                        y[right] -= dy * movement;
                        for index in [left, right] {
                            let inset = feet[index] + 3.;
                            let within = |value: f64, side: f64| value.min(side / 2. - inset).max(-side / 2. + inset);
                            (x[index], y[index]) = (within(x[index], field.width), within(y[index], field.height));
                        }
                        moved = true;
                    }
                }
                if !moved {
                    break;
                }
            }
            crowded = (0..count).any(|left| {
                (left + 1..count).any(|right| hypot(x[left] - x[right], y[left] - y[right]) + 1e-6 < required(left, right))
            });
        }
        if crowded {
            let most = feet.iter().copied().fold(f64::MIN, f64::max);
            let largest = sizes.iter().copied().fold(f64::MIN, f64::max);
            let spacing = most * 2. + gap(largest, largest, field.margin);
            let slots = |side: f64| ((side - (most + 3.) * 2.) / spacing).floor().max(0.) + 1.;
            let (columns, rows) = (slots(field.width) as usize, slots(field.height) as usize);
            if columns * rows >= count {
                let start = |slots: usize| -((slots - 1) as f64 * spacing) / 2.;
                let place = |slot: usize| {
                    let (column, row) = (slot % columns, slot / columns);
                    (start(columns) + column as f64 * spacing, start(rows) + row as f64 * spacing)
                };
                let mut free: Vec<usize> = (0..columns * rows).collect();
                let mut order: Vec<usize> = (0..count).collect();
                order.sort_by(|&a, &b| feet[b].total_cmp(&feet[a]).then(a.cmp(&b)));
                for index in order {
                    let far = |slot: usize| (place(slot).0 - x[index]).powi(2) + (place(slot).1 - y[index]).powi(2);
                    let nearest = (0..free.len()).min_by(|&a, &b| far(free[a]).total_cmp(&far(free[b])));
                    if let Some(nearest) = nearest {
                        (x[index], y[index]) = place(free.remove(nearest));
                    }
                }
            }
        }
        for (node, (x, y)) in self.nodes.iter_mut().zip(x.iter().zip(y)) {
            (node.x, node.y) = (x * 2. / span_x, y * 2. / span_y);
        }
    }

    /// `applyGraphLevelOfDetail`: closes the deep branches of a network too large for its room.
    pub fn detailed(&self, forest: &Forest, open: &HashSet<SharedString>, field: Field) -> Self {
        let profile = Profile::of(self, field);
        let count = self.nodes.len();
        let mut order: Vec<(usize, usize)> =
            (0..count).filter(|&index| forest.parent[index].is_none()).map(|root| (root, 0)).collect();
        // Its own order of nodes, not the one the branches were drawn in.
        let mut children = vec![Vec::new(); count];
        for index in 0..count {
            if let Some(parent) = forest.parent[index] {
                children[parent].push(index);
            }
        }
        let mut at = 0;
        while let Some(&(node, depth)) = order.get(at) {
            order.extend(children[node].iter().map(|&child| (child, depth + 1)));
            at += 1;
        }
        let deepest = order.iter().map(|(_, depth)| *depth).max().unwrap_or(0);
        let mut shown = 0;
        let mut limit = None;
        for level in 0..=deepest {
            shown += order.iter().filter(|(_, depth)| *depth == level).count();
            if shown > profile.nodes {
                limit = Some(level.saturating_sub(1));
                break;
            }
        }
        let mut instead = vec![None; count];
        let mut extra = Vec::new();
        for &(root, depth) in &order {
            let source = &self.nodes[root];
            if Some(depth) != limit || children[root].is_empty() || open.contains(&source.id) {
                continue;
            }
            let (mut members, mut pending) = (0, vec![root]);
            while let Some(member) = pending.pop() {
                members += 1;
                instead[member] = Some(extra.len());
                pending.extend(&children[member]);
            }
            extra.push(Node {
                id: format!("__graph-summary__:{}", encoded(&source.id)).into(),
                label: format!("{} subtree ({members})", source.label).into(),
                size: source.size + f64::from(members).log2().ceil() * profile.step,
                trunk: true,
                branch: Some(source.id.clone()),
                ..source.clone()
            });
        }
        let mut data = self.replace(&instead, extra, true);
        let mut named: Vec<usize> = (0..data.nodes.len()).filter(|&index| data.nodes[index].trunk).collect();
        named.sort_by(|&a, &b| {
            let (a, b) = (&data.nodes[a], &data.nodes[b]);
            let whole = b.branch.is_some().cmp(&a.branch.is_some());
            let rank = |node: &Node| node.rank.unwrap_or(usize::MAX);
            whole.then(rank(a).cmp(&rank(b))).then_with(|| compare(&a.id, &b.id))
        });
        for &index in named.iter().skip(profile.labels) {
            data.nodes[index].trunk = false;
        }
        for node in &mut data.nodes {
            node.size = rounded(node.size * profile.scale);
        }
        data
    }

    /// `searchGraphNodes`: the nodes whose id, name or community holds the text.
    pub fn search(&self, query: &str) -> Vec<usize> {
        let needle = query.trim().to_lowercase();
        let holds = |node: &Node| [&node.id, &node.label, &node.community].iter().any(|text| text.to_lowercase().contains(&needle));
        (0..self.nodes.len()).filter(|&index| holds(&self.nodes[index])).collect()
    }

    /// `reduceGraphFocus`: the node people look at larger, what it links to near it, the rest quiet.
    pub fn focus(&self, focus: Option<&str>, field: Field) -> Focus {
        let place = focus.and_then(|focus| self.place(focus));
        let near: HashSet<usize> = self
            .edges
            .iter()
            .flat_map(|edge| [(edge.source, edge.target), (edge.target, edge.source)])
            .filter(|(from, _)| Some(*from) == place)
            .map(|(_, to)| to)
            .collect();
        let wanted: Vec<f64> = (0..self.nodes.len())
            .map(|index| match () {
                () if focus.is_none() => 1.,
                () if Some(index) == place => FOCUSED,
                () if near.contains(&index) => NEIGHBOUR,
                () => REST,
            })
            .collect();
        let scale = |index: usize, progress: f64| match wanted[index] {
            wanted if wanted <= 1. => wanted,
            wanted => 1. + (wanted - 1.) * progress,
        };
        let (span_x, span_y) = field.spans(0.);
        let apart = |left: usize, right: usize, progress: f64| {
            let (first, second) = (&self.nodes[left], &self.nodes[right]);
            let (radius, other) = (first.size * scale(left, progress), second.size * scale(right, progress));
            let distance = hypot((first.x - second.x) / 2. * span_x, (first.y - second.y) / 2. * span_y);
            distance + 1e-6 >= radius + other + gap(radius, other, field.margin)
        };
        // Only the circles that grow are measured again at each size.
        let (grown, quiet): (Vec<usize>, Vec<usize>) = (0..self.nodes.len()).partition(|&index| wanted[index] > 1.);
        let clear = |progress| grown.iter().all(|&left| (0..self.nodes.len()).all(|right| left == right || apart(left, right, progress)));
        let settled = || quiet.iter().enumerate().all(|(at, &left)| quiet[at + 1..].iter().all(|&right| apart(left, right, 0.)));
        let mut growth = 1.;
        if focus.is_some() && !settled() {
            growth = 0.;
        } else if focus.is_some() && !clear(1.) {
            let (mut lower, mut upper) = (0., 1.);
            for _ in 0..24 {
                let middle = (lower + upper) / 2.;
                if clear(middle) { lower = middle } else { upper = middle }
            }
            growth = lower;
        }
        let far = |index: usize| focus.is_some() && Some(index) != place && !near.contains(&index);
        let nodes = self.nodes.iter().enumerate().map(|(index, node)| FocusedNode {
            color: if far(index) { GraphColor::Muted } else { node.color },
            named: node.trunk
                || place == Some(index)
                || (near.len() < NEIGHBOUR_LABELS && near.contains(&index)),
            radius: node.size * scale(index, growth),
        });
        let edges = self.edges.iter().map(|edge| {
            let touches = place.is_some_and(|place| edge.source == place || edge.target == place);
            FocusedEdge {
                color: if focus.is_some() && !touches { GraphColor::Muted } else { edge.color },
                label: edge.label.as_ref().filter(|_| touches).map(shortened),
            }
        });
        Focus { nodes: nodes.collect(), edges: edges.collect() }
    }

    /// Where names fit without covering a circle or each other: the graph's own first, then the edges'.
    pub fn labels(&self, focus: &Focus, active: Option<&str>, field: Field) -> Vec<Label> {
        let at = |index: usize| field.place(self.nodes[index].x, self.nodes[index].y);
        let circles: Vec<_> = (0..self.nodes.len()).map(|index| (at(index), focus.nodes[index].radius + 3.)).collect();
        let mut taken: Vec<[f64; 4]> = Vec::new();
        let mut labels = Vec::new();
        let width = |text: &str| (text.encode_utf16().count() as f64 * 7.5).max(16.);
        let mut accept = |text: SharedString, places: &[(f64, f64)], required: bool| {
            let half = width(&text) / 2.;
            let around = |(x, y): (f64, f64)| [x - half, x + half, y - 12., y + 4.];
            let fits = |place: &(f64, f64)| {
                let [left, right, top, bottom] = around(*place);
                let inside = left >= 4. && right <= field.width - 4. && top >= 4. && bottom <= field.height - 4.;
                inside
                    && taken.iter().all(|other| {
                        left >= other[1] + 2. || right <= other[0] - 2. || top >= other[3] + 2. || bottom <= other[2] - 2.
                    })
                    && circles.iter().all(|((x, y), radius)| {
                        let (near_x, near_y) = (left.max(x.min(right)), top.max(y.min(bottom)));
                        hypot(x - near_x, y - near_y) > radius + 2.
                    })
            };
            let anywhere = || {
                let rows = std::iter::successors(Some(18.), |y| Some(y + 18.)).take_while(|y| *y <= field.height - 8.);
                // The last free place of the first row that has one, as the web's loop leaves it.
                rows.filter_map(|y| {
                    let columns = std::iter::successors(Some(half + 6.), |x| Some(x + 18.));
                    columns.take_while(|x| *x <= field.width - half - 6.).map(|x| (x, y)).filter(|place| fits(place)).last()
                })
                .next()
            };
            let place = places.iter().copied().find(|place| fits(place)).or_else(|| if required { anywhere() } else { None });
            if let Some(place) = place {
                taken.push(around(place));
                labels.push(Label { text, x: place.0, y: place.1 });
            }
        };
        let mut degrees = vec![0; self.nodes.len()];
        for edge in self.edges.iter() {
            degrees[edge.source] += 1;
            degrees[edge.target] += 1;
        }
        let first = |index: usize| active == Some(self.nodes[index].id.as_ref());
        let mut named: Vec<usize> = (0..self.nodes.len()).filter(|&index| focus.nodes[index].named).collect();
        named.sort_by(|&a, &b| {
            let rank = |index: usize| self.nodes[index].rank.unwrap_or(usize::MAX);
            first(b).cmp(&first(a)).then(rank(a).cmp(&rank(b))).then(degrees[b].cmp(&degrees[a])).then(a.cmp(&b))
        });
        for index in named {
            let ((x, y), radius) = circles[index];
            let text = self.nodes[index].label.clone();
            let aside = radius + 8. + width(&text) / 2.;
            let places = [
                (x, y + radius + 16.),
                (x, y - radius - 8.),
                (x + aside, y + 4.),
                (x - aside, y + 4.),
                (x + aside, y + radius + 12.),
                (x - aside, y + radius + 12.),
                (x + aside, y - radius - 4.),
                (x - aside, y - radius - 4.),
            ];
            accept(text, &places, first(index));
        }
        for (edge, shown) in self.edges.iter().zip(&focus.edges) {
            let Some(text) = shown.label.clone() else { continue };
            let (from, to) = (at(edge.source), at(edge.target));
            let length = hypot(to.0 - from.0, to.1 - from.1).max(1.);
            let normal = (-(to.1 - from.1) / length, (to.0 - from.0) / length);
            let places = [0.5, 0.35, 0.65, 0.2, 0.8].into_iter().flat_map(|progress| {
                [0., 18., -18., 32., -32.].map(|offset| {
                    let x = from.0 + (to.0 - from.0) * progress + normal.0 * offset;
                    (x, from.1 + (to.1 - from.1) * progress + normal.1 * offset + 4.)
                })
            });
            accept(text, &places.collect::<Vec<_>>(), false);
        }
        labels
    }
}

pub(super) struct Community {
    pub id: SharedString,
    pub label: SharedString,
    pub color: GraphColor,
    pub members: Vec<usize>,
}

/// The room a network has, in pixels, and the clear space between its circles.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Field {
    pub width: f64,
    pub height: f64,
    pub margin: f64,
}

/// What the web leaves around the drawing.
pub(super) const PADDING: f64 = 40.;

impl Field {
    fn spans(&self, least: f64) -> (f64, f64) {
        ((self.width - PADDING * 2.).max(least), (self.height - PADDING * 2.).max(least))
    }

    /// Where a node's place falls.
    pub fn place(&self, x: f64, y: f64) -> (f64, f64) {
        ((x + 1.) / 2. * (self.width - PADDING * 2.) + PADDING, (y + 1.) / 2. * (self.height - PADDING * 2.) + PADDING)
    }
}

/// `deriveGraphLevelOfDetail`: how many circles and names the room takes, and how large.
struct Profile {
    nodes: usize,
    scale: f64,
    step: f64,
    labels: usize,
}

impl Profile {
    fn of(data: &Network, field: Field) -> Self {
        let (span_x, span_y) = field.spans(1.);
        let area = span_x * span_y;
        let count = data.nodes.len() as f64;
        let sum = data.nodes.iter().fold(0., |sum, node| sum + node.size);
        let average = if data.nodes.is_empty() { 8. } else { sum / count };
        let holds = |radius: f64| (area * 0.68 / (std::f64::consts::PI * (radius + 2.).powi(2))).floor().max(1.);
        let scale = rounded((holds(average) / count.max(1.)).sqrt().clamp(0.35, 1.));
        Self {
            nodes: holds(average * scale) as usize,
            scale,
            step: rounded((scale * 2.).max(1.)),
            labels: (48. * scale / (count / 100.).max(1.).sqrt()).floor().max(1.) as usize,
        }
    }
}

pub(super) struct Focus {
    pub nodes: Vec<FocusedNode>,
    pub edges: Vec<FocusedEdge>,
}

pub(super) struct FocusedNode {
    pub color: GraphColor,
    pub named: bool,
    pub radius: f64,
}

pub(super) struct FocusedEdge {
    pub color: GraphColor,
    pub label: Option<SharedString>,
}

/// A name, by the middle of its baseline.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Label {
    pub text: SharedString,
    pub x: f64,
    pub y: f64,
}

struct Pair {
    left: usize,
    right: usize,
    target: f64,
    weight: f64,
}

/// Which node each one hangs from.
#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct Forest {
    pub parent: Vec<Option<usize>>,
    pub children: Vec<Vec<usize>>,
}

#[derive(Clone, Copy)]
struct Visit {
    node: usize,
    distance: f64,
    owner: usize,
}

impl Forest {
    /// `partitionGraphByCentrality`: each node under the main node nearest to it.
    fn new(data: &Network, hubs: &[usize], seed: i64) -> Self {
        let count = data.nodes.len();
        let mut adjacency = vec![Vec::new(); count];
        for edge in data.edges.iter() {
            adjacency[edge.source].push((edge.target, edge.weight));
            adjacency[edge.target].push((edge.source, edge.weight));
        }
        let name = |index: usize| data.nodes[index].id.as_ref();
        for near in &mut adjacency {
            near.sort_by(|a, b| b.1.total_cmp(&a.1).then_with(|| compare(name(a.0), name(b.0))));
        }
        // The rank of the main node each one is under.
        let mut owner: Vec<Option<usize>> = vec![None; count];
        let mut distance = vec![f64::INFINITY; count];
        let mut parent = vec![None; count];
        let mut settled = vec![false; count];
        let mut main = vec![false; count];
        let before = |a: &Visit, b: &Visit| {
            let by = a.distance - b.distance;
            if by.abs() > 1e-9 {
                return by.total_cmp(&0.);
            }
            a.owner.cmp(&b.owner).then_with(|| compare(name(a.node), name(b.node)))
        };
        let mut queue = Vec::new();
        for (rank, &hub) in hubs.iter().enumerate() {
            (owner[hub], distance[hub], main[hub]) = (Some(rank), 0., true);
            push(&mut queue, Visit { node: hub, distance: 0., owner: rank }, &before);
        }
        while let Some(visit) = pop(&mut queue, &before) {
            let node = visit.node;
            if settled[node] || (visit.distance - distance[node]).abs() > 1e-9 || Some(visit.owner) != owner[node] {
                continue;
            }
            settled[node] = true;
            for &(next, weight) in &adjacency[node] {
                if main[next] && next != hubs[visit.owner] {
                    continue;
                }
                let candidate = distance[node] + 1. / weight.max(0.01);
                let tie = owner[next].is_some_and(|owner| (candidate - distance[next]).abs() <= 1e-9 && visit.owner < owner);
                if owner[next].is_none() || candidate < distance[next] - 1e-9 || tie {
                    (distance[next], owner[next], parent[next]) = (candidate, Some(visit.owner), Some(node));
                    push(&mut queue, Visit { node: next, distance: candidate, owner: visit.owner }, &before);
                }
            }
        }
        for index in 0..count {
            if owner[index].is_none() {
                parent[index] = Some(hubs[0]);
            }
        }
        let mut children = vec![Vec::new(); count];
        for (index, parent) in parent.iter().enumerate() {
            if let Some(parent) = parent {
                children[*parent].push(index);
            }
        }
        for (index, children) in children.iter_mut().enumerate() {
            let order = |child: usize| stable(seed, &format!("{}:{}", name(index), name(child)));
            children.sort_by(|&a, &b| order(a).total_cmp(&order(b)).then_with(|| compare(name(a), name(b))));
        }
        Self { parent, children }
    }
}

type Before<'a> = &'a dyn Fn(&Visit, &Visit) -> std::cmp::Ordering;

/// The web's own heap: its order allows for rounding, which `BinaryHeap` does not.
fn push(queue: &mut Vec<Visit>, visit: Visit, before: Before) {
    queue.push(visit);
    let mut index = queue.len() - 1;
    while index > 0 {
        let parent = (index - 1) / 2;
        if before(&queue[parent], &visit).is_le() {
            break;
        }
        queue[index] = queue[parent];
        index = parent;
    }
    queue[index] = visit;
}

fn pop(queue: &mut Vec<Visit>, before: Before) -> Option<Visit> {
    let first = queue.first().copied();
    let last = queue.pop()?;
    if queue.is_empty() {
        return first;
    }
    let mut index = 0;
    while index * 2 + 1 < queue.len() {
        let (left, right) = (index * 2 + 1, index * 2 + 2);
        let child = if right < queue.len() && before(&queue[right], &queue[left]).is_lt() { right } else { left };
        if before(&last, &queue[child]).is_le() {
            break;
        }
        queue[index] = queue[child];
        index = child;
    }
    queue[index] = last;
    first
}

/// How many edges away every node is, or -1.
fn steps(adjacency: &[Vec<usize>], source: usize) -> Vec<i32> {
    let mut distances = vec![-1; adjacency.len()];
    distances[source] = 0;
    let mut queue = VecDeque::from([source]);
    while let Some(node) = queue.pop_front() {
        for &next in &adjacency[node] {
            if distances[next] == -1 {
                distances[next] = distances[node] + 1;
                queue.push_back(next);
            }
        }
    }
    distances
}

/// The radius a node takes, with its name and its focus.
fn footprint(node: &Node) -> f64 {
    let label = (node.label.encode_utf16().count() as f64 * 7.5).max(16.) / 2.;
    (node.size * (FOCUSED + PULSE)).max((node.size * 2.).min(label))
}

fn gap(left: f64, right: f64, margin: f64) -> f64 {
    margin * (left.min(right) / 8.).max(1.)
}

fn shortened(label: &SharedString) -> SharedString {
    let letters: Vec<u16> = label.encode_utf16().collect();
    if letters.len() <= EDGE_LABEL {
        return label.clone();
    }
    format!("{}…", String::from_utf16_lossy(&letters[..EDGE_LABEL - 1])).into()
}

/// `encodeURIComponent`.
fn encoded(text: &str) -> String {
    let plain = |byte: u8| byte.is_ascii_alphanumeric() || b"-_.!~*'()".contains(&byte);
    text.bytes().map(|byte| if plain(byte) { char::from(byte).to_string() } else { format!("%{byte:02X}") }).collect()
}

/// A number from 0 to 1 that a text always gives.
fn stable(seed: i64, text: &str) -> f64 {
    let mut hash = 2_166_136_261 ^ seed as u32;
    for unit in text.encode_utf16() {
        hash = (hash ^ u32::from(unit)).wrapping_mul(16_777_619);
    }
    f64::from(hash) / 4_294_967_296.
}

/// `seededRandom`: the same numbers for the same seed.
pub(super) struct Random(u32);

impl Random {
    pub fn new(seed: i64) -> Self {
        Self(seed as u32 ^ 0x9e37_79b9)
    }

    pub fn unit(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x6d2b_79f5);
        let mut value = self.0;
        value = (value ^ (value >> 15)).wrapping_mul(value | 1);
        value ^= value.wrapping_add((value ^ (value >> 7)).wrapping_mul(value | 61));
        f64::from(value ^ (value >> 14)) / 4_294_967_296.
    }

    pub fn below(&mut self, count: usize) -> usize {
        (self.unit() * count as f64).floor() as usize
    }
}

/// The box around a community.
pub(super) struct Group {
    pub color: GraphColor,
    pub min: (f64, f64),
    pub max: (f64, f64),
}

/// `graphOverlays`: the boxes, the lines that are not straight, and whether bundling was too much.
#[derive(Default)]
pub(super) struct Overlay {
    pub groups: Vec<Group>,
    pub paths: HashMap<usize, Vec<(f64, f64)>>,
    pub skipped: bool,
}

/// The most edges that are bundled.
const BUNDLED: usize = 1500;

impl Overlay {
    pub fn new(data: &Network, grouped: bool, bundled: bool) -> Self {
        let mut overlay = Self { skipped: bundled && data.edges.len() > BUNDLED, ..Self::default() };
        if grouped {
            let communities = data.communities();
            let mut group_of = vec![0; data.nodes.len()];
            for (index, community) in communities.iter().enumerate() {
                let start = ((f64::INFINITY, f64::INFINITY), (f64::NEG_INFINITY, f64::NEG_INFINITY));
                let (min, max) = community.members.iter().fold(start, |(min, max), &member| {
                    group_of[member] = index;
                    let node = &data.nodes[member];
                    ((min.0.min(node.x), min.1.min(node.y)), (max.0.max(node.x), max.1.max(node.y)))
                });
                overlay.groups.push(Group {
                    color: community.color,
                    min: (min.0 - 0.05, min.1 - 0.05),
                    max: (max.0 + 0.05, max.1 + 0.05),
                });
            }
            for (index, edge) in data.edges.iter().enumerate() {
                let (from, to) = (group_of[edge.source], group_of[edge.target]);
                if from != to {
                    let at = |node: usize| (data.nodes[node].x, data.nodes[node].y);
                    let (source, target) = (at(edge.source), at(edge.target));
                    let ends = vec![
                        overlay.groups[from].exit(source, target),
                        overlay.groups[to].exit(target, source),
                    ];
                    overlay.paths.insert(index, ends);
                }
            }
        }
        if bundled && !overlay.skipped {
            for (index, points) in bundle(data) {
                overlay.paths.entry(index).or_insert(points);
            }
        }
        overlay
    }
}

impl Group {
    /// Where the line from `p` to `q` leaves the box.
    fn exit(&self, p: (f64, f64), q: (f64, f64)) -> (f64, f64) {
        let (dx, dy) = (q.0 - p.0, q.1 - p.1);
        let reach = |delta: f64, at: f64, min: f64, max: f64| match delta {
            delta if delta > 0. => (max - at) / delta,
            delta if delta < 0. => (min - at) / delta,
            _ => 1.,
        };
        let part = reach(dx, p.0, self.min.0, self.max.0).min(reach(dy, p.1, self.min.1, self.max.1)).clamp(0., 1.);
        (p.0 + dx * part, p.1 + dy * part)
    }
}

type Point = (f64, f64);

/// An edge as the bundling sees it.
struct Segment {
    edge: usize,
    s: Point,
    t: Point,
    length: f64,
}

fn between(a: Point, b: Point) -> f64 {
    hypot(a.0 - b.0, a.1 - b.1)
}

fn middle(a: Point, b: Point) -> Point {
    ((a.0 + b.0) / 2., (a.1 + b.1) / 2.)
}

impl Segment {
    /// How much of the other edge lies beside this one.
    fn sees(&self, other: &Segment) -> f64 {
        let onto = |point: Point| {
            let (s, t) = (self.s, self.t);
            let along = ((s.1 - point.1) * (s.1 - t.1) - (s.0 - point.0) * (t.0 - s.0)) / (self.length * self.length);
            (s.0 + along * (t.0 - s.0), s.1 + along * (t.1 - s.1))
        };
        let (from, to) = (onto(other.s), onto(other.t));
        let length = between(from, to);
        if length < 1e-6 {
            return 0.;
        }
        (1. - 2. * between(middle(from, to), middle(other.s, other.t)) / length).max(0.)
    }

    /// Whether two edges run together: by angle, by length, by distance and side by side.
    fn joins(&self, other: &Segment) -> bool {
        let dot = (self.t.0 - self.s.0) * (other.t.0 - other.s.0) + (self.t.1 - self.s.1) * (other.t.1 - other.s.1);
        let angle = (dot / (self.length * other.length)).abs();
        let average = (self.length + other.length) / 2.;
        let scale = 2. / (average / self.length.min(other.length) + self.length.max(other.length) / average);
        let position = average / (average + between(middle(self.s, self.t), middle(other.s, other.t)));
        angle * scale * position * self.sees(other).min(other.sees(self)) >= 0.6
    }
}

/// The same line through `interior` points at equal steps, and its ends.
fn resample(points: &[Point], interior: usize) -> Vec<Point> {
    let mut along = vec![0.];
    for pair in points.windows(2) {
        along.push(along[along.len() - 1] + between(pair[1], pair[0]));
    }
    let total = along[along.len() - 1];
    if total < 1e-6 {
        return vec![points[0]; interior + 2];
    }
    let mut part = 1;
    let sampled = (0..interior + 2).map(|index| {
        let target = total * index as f64 / (interior + 1) as f64;
        while part < points.len() - 1 && along[part] < target {
            part += 1;
        }
        let span = along[part] - along[part - 1];
        let share = ((target - along[part - 1]) / if span == 0. { 1. } else { span }).clamp(0., 1.);
        let (from, to) = (points[part - 1], points[part]);
        (from.0 + share * (to.0 - from.0), from.1 + share * (to.1 - from.1))
    });
    sampled.collect()
}

/// `bundleEdges`: edges that run together share a path (Holten and van Wijk).
fn bundle(data: &Network) -> HashMap<usize, Vec<Point>> {
    let at = |node: usize| (data.nodes[node].x, data.nodes[node].y);
    let mut result: HashMap<usize, Vec<Point>> =
        data.edges.iter().enumerate().map(|(index, edge)| (index, vec![at(edge.source), at(edge.target)])).collect();
    let segments: Vec<Segment> = data
        .edges
        .iter()
        .enumerate()
        .map(|(edge, each)| {
            let (s, t) = (at(each.source), at(each.target));
            Segment { edge, s, t, length: between(s, t) }
        })
        .filter(|segment| segment.length >= 1e-6)
        .collect();
    if segments.len() < 2 {
        return result;
    }
    let mut near = vec![Vec::new(); segments.len()];
    for left in 0..segments.len() {
        for right in left + 1..segments.len() {
            if segments[left].joins(&segments[right]) {
                near[left].push(right);
                near[right].push(left);
            }
        }
    }
    let (mut points, mut step) = (1, 0.02);
    let mut rounds: f64 = if data.edges.len() > 700 { 12. } else { 25. };
    let mut lines: Vec<Vec<Point>> = segments.iter().map(|segment| resample(&[segment.s, segment.t], points)).collect();
    for _ in 0..4 {
        for _ in 0..(rounds + 0.5).floor().max(1.) as usize {
            let moves: Vec<Vec<Point>> = (0..segments.len())
                .map(|index| {
                    let line = &lines[index];
                    let spring = 0.1 / (segments[index].length * (points + 1) as f64);
                    let inner = (1..=points).map(|place| {
                        let (before, here, after) = (line[place - 1], line[place], line[place + 1]);
                        let mut force =
                            (spring * (before.0 - 2. * here.0 + after.0), spring * (before.1 - 2. * here.1 + after.1));
                        for &other in &near[index] {
                            let (dx, dy) = (lines[other][place].0 - here.0, lines[other][place].1 - here.1);
                            if dx.abs() > 1e-6 || dy.abs() > 1e-6 {
                                let distance = hypot(dx, dy);
                                force = (force.0 + dx / distance, force.1 + dy / distance);
                            }
                        }
                        (step * force.0, step * force.1)
                    });
                    inner.collect()
                })
                .collect();
            for (line, moves) in lines.iter_mut().zip(moves) {
                for (point, by) in line[1..].iter_mut().zip(moves) {
                    *point = (point.0 + by.0, point.1 + by.1);
                }
            }
        }
        step *= 0.5;
        points *= 2;
        rounds *= 2. / 3.;
        lines.iter_mut().for_each(|line| *line = resample(line, points));
    }
    result.extend(segments.iter().map(|segment| segment.edge).zip(lines));
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Twelve nodes in three communities, with what `graph.ts` answers for them.
    fn small() -> (Vec<GraphNode>, Vec<GraphEdge>) {
        let named = |index: usize| match index {
            0 | 3 | 6 | 9 => GraphNode::new(format!("n{index}")),
            _ => GraphNode::new(format!("n{index}")).label(format!("Node {index}")),
        };
        let nodes = (0..12).map(|index| match index {
            0 => named(index).size(6.),
            5 => named(index).size(11.),
            10 => named(index).size(9.),
            _ => named(index),
        });
        let links = [
            (3, 0, 1.), (4, 1, 3.), (5, 2, 2.), (6, 3, 3.), (7, 1, 3.), (8, 2, 1.), (9, 6, 1.), (10, 4, 1.), (11, 2, 3.),
            (11, 9, 1.4824473857879639), (0, 7, 0.9919171333312988), (2, 10, 0.13782620429992676),
        ];
        let edges = links.map(|(source, target, weight)| GraphEdge::new(format!("n{source}"), format!("n{target}")).weight(weight));
        (nodes.collect(), edges.into())
    }

    const FIELD: Field = Field { width: 640., height: 400., margin: 4. };

    #[test]
    fn a_network_is_arranged_where_the_web_arranges_it() {
        let (nodes, edges) = small();
        let (network, forest) = Network::new(&nodes, &edges).unwrap().grouped(0).arrange(0, None, FIELD);
        let places = [
            (1, 0.910714, -0.319651), (2, 0.620163, 0.499529), (3, -0.556568, 0.345540), (1, 0.570462, -0.615508),
            (2, 0.241568, 0.732300), (3, -0.910714, 0.632115), (1, 0.136794, -0.732300), (2, 0.840533, 0.121423),
            (3, -0.849111, 0.015343), (3, -0.248598, -0.487804), (2, -0.185477, 0.616421), (3, -0.484097, -0.103764),
        ];
        for (node, (community, x, y)) in network.nodes.iter().zip(places) {
            assert_eq!(node.community, format!("community-{community}"), "{}", node.id);
            assert!((node.x - x).abs() < 1e-6 && (node.y - y).abs() < 1e-6, "{}: {} {}", node.id, node.x, node.y);
        }
        let trunk: Vec<_> = network.nodes.iter().filter(|node| node.trunk).map(|node| (node.id.as_ref(), node.rank)).collect();
        assert_eq!(trunk, [("n1", Some(2)), ("n2", Some(0)), ("n11", Some(1))]);

        // Around the focus, its neighbours keep their color and their names; the rest steps back.
        let shown = network.detailed(&forest, &HashSet::new(), FIELD);
        let focus = shown.focus(Some("n1"), FIELD);
        let lit: Vec<_> = focus.nodes.iter().enumerate().filter(|(_, node)| node.color != GraphColor::Muted).map(|(index, _)| index).collect();
        assert_eq!(lit, [1, 4, 7]);
        let labels = shown.labels(&focus, Some("n1"), FIELD);
        let names: Vec<_> = labels.iter().map(|label| (label.text.as_ref(), label.x.round(), label.y.round())).collect();
        assert_eq!(names, [
            ("Node 1", 494., 311.), ("Node 2", 164., 283.), ("Node 11", 184., 211.), ("Node 4", 388., 345.), ("Node 7", 555., 247.),
        ]);
    }

    #[test]
    fn a_closed_community_is_one_node_and_a_broken_link_is_refused() {
        let (nodes, mut edges) = small();
        let network = Network::new(&nodes, &edges).unwrap().grouped(0).close(&["community-2".into()]);
        assert_eq!(network.nodes.len(), 9);
        assert_eq!(network.nodes.iter().filter(|node| node.closed.is_some()).count(), 1);
        edges.push(GraphEdge::new("n1", "nowhere"));
        assert!(Network::new(&nodes, &edges).is_err());
        assert!(Network::new(&[nodes[0].clone(), nodes[0].clone()], &[]).is_err());
    }
}
