//! Finds the groups in a network with the Leiden method (Traag and others, 2019), step for
//! step as the web's `@aflsolutions/graphology-communities-leiden` (MIT, Guillaume Plique),
//! so both give the same groups for the same seed.
use super::graph_model::Random;
use std::collections::{BTreeMap, HashMap};

/// Weights by community, in the order they were first given.
struct Sparse {
    dense: Vec<usize>,
    values: Vec<f64>,
    place: Vec<usize>,
    size: usize,
}

impl Sparse {
    fn new(capacity: usize) -> Self {
        Self { dense: vec![0; capacity], values: vec![0.; capacity], place: vec![0; capacity], size: 0 }
    }

    fn get(&self, member: usize) -> Option<f64> {
        let place = self.place[member];
        (place < self.size && self.dense[place] == member).then(|| self.values[place])
    }

    fn set(&mut self, member: usize, value: f64) {
        if self.get(member).is_none() {
            self.place[member] = self.size;
            self.dense[self.size] = member;
            self.size += 1;
        }
        self.values[self.place[member]] = value;
    }

    fn add(&mut self, member: usize, value: f64) {
        self.set(member, self.get(member).unwrap_or(0.) + value);
    }
}

/// The network and its communities, which become the nodes of a smaller network each round.
struct Index {
    /// How many nodes this round has.
    count: usize,
    total: f64,
    starts: Vec<usize>,
    near: Vec<(usize, f64)>,
    loops: Vec<f64>,
    belongs: Vec<usize>,
    /// Which of this round's nodes each of the first ones is in.
    mapping: Vec<usize>,
    members: Vec<usize>,
    unused: Vec<usize>,
    weights: Vec<f64>,
}

impl Index {
    fn new(count: usize, edges: &[(usize, usize, f64)]) -> Self {
        let mut near = vec![Vec::new(); count];
        let (mut total, mut weights) = (0., vec![0.; count]);
        for &(source, target, weight) in edges {
            total += weight;
            for (from, to) in [(source, target), (target, source)] {
                weights[from] += weight;
                near[from].push((to, weight));
            }
        }
        let mut index = Self {
            count,
            total,
            starts: vec![0],
            near: Vec::with_capacity(edges.len() * 2),
            loops: vec![0.; count],
            belongs: (0..count).collect(),
            mapping: (0..count).collect(),
            members: vec![1; count],
            unused: Vec::new(),
            weights,
        };
        for near in near {
            // The web fills each node's part from its end.
            index.near.extend(near.into_iter().rev());
            index.starts.push(index.near.len());
        }
        index
    }

    fn near(&self, node: usize) -> &[(usize, f64)] {
        &self.near[self.starts[node]..self.starts[node + 1]]
    }

    fn degree(&self, node: usize) -> f64 {
        self.near(node).iter().fold(0., |sum, (_, weight)| sum + weight)
    }

    /// Puts a node by itself, and says where.
    fn isolate(&mut self, node: usize, degree: f64) -> usize {
        let from = self.belongs[node];
        if self.members[from] == 1 {
            return from;
        }
        let to = self.unused.pop().unwrap_or(from);
        self.shift(node, degree, from, to);
        to
    }

    fn shift(&mut self, node: usize, degree: f64, from: usize, to: usize) {
        self.weights[from] -= degree + self.loops[node];
        self.weights[to] += degree + self.loops[node];
        self.belongs[node] = to;
        self.members[from] -= 1;
        self.members[to] += 1;
    }

    fn place(&mut self, node: usize, degree: f64, to: usize) {
        let from = self.belongs[node];
        let emptied = self.members[from] == 1;
        self.shift(node, degree, from, to);
        if emptied {
            self.unused.push(from);
        }
    }

    /// What a node gains in a community, next to being alone.
    fn gain(&self, node: usize, degree: f64, shared: f64, community: usize, own: bool) -> f64 {
        let degree = degree + self.loops[node];
        let weight = self.weights[community] - if own { degree } else { 0. };
        shared - degree * weight / (2. * self.total)
    }

    /// Makes a node of each community, and says which.
    fn shrink(&mut self) -> HashMap<usize, usize> {
        struct Whole {
            near: BTreeMap<usize, f64>,
            weight: f64,
            inside: f64,
        }
        let mut names = HashMap::new();
        let mut wholes: Vec<Whole> = Vec::new();
        for node in 0..self.count {
            let community = self.belongs[node];
            self.belongs[node] = *names.entry(community).or_insert_with(|| {
                wholes.push(Whole { near: BTreeMap::new(), weight: self.weights[community], inside: 0. });
                wholes.len() - 1
            });
        }
        for node in &mut self.mapping {
            *node = self.belongs[*node];
        }
        for node in 0..self.count {
            let whole = self.belongs[node];
            wholes[whole].inside += self.loops[node];
            for &(next, weight) in self.near(node) {
                let other = self.belongs[next];
                if other == whole {
                    wholes[whole].inside += weight;
                } else {
                    *wholes[whole].near.entry(other).or_insert(0.) += weight;
                }
            }
        }
        self.count = wholes.len();
        self.near.clear();
        self.starts = vec![0];
        self.unused.clear();
        for (index, whole) in wholes.into_iter().enumerate() {
            (self.weights[index], self.loops[index]) = (whole.weight, whole.inside);
            (self.members[index], self.belongs[index]) = (1, index);
            self.near.extend(whole.near);
            self.starts.push(self.near.len());
        }
        names
    }
}

/// The second half of a round: splits each community into parts that hold together.
struct Refine {
    /// The nodes, those of one community together.
    sorted: Vec<usize>,
    weights: Vec<f64>,
    degrees: Vec<f64>,
    joined: Vec<bool>,
    outside: Vec<f64>,
    belongs: Vec<usize>,
    near: Sparse,
    sums: Vec<f64>,
}

impl Refine {
    fn new(count: usize) -> Self {
        Self {
            sorted: vec![0; count],
            weights: vec![0.; count],
            degrees: vec![0.; count],
            joined: vec![false; count],
            outside: vec![0.; count],
            belongs: vec![0; count],
            near: Sparse::new(count),
            sums: vec![0.; count],
        }
    }

    /// Where each community's nodes start and end, once they are together.
    fn sort(&mut self, index: &Index) -> Vec<(usize, usize)> {
        let mut bounds = Vec::new();
        let mut ends = vec![0; index.count];
        let mut at = 0;
        for community in 0..index.count {
            if index.members[community] != 0 {
                bounds.push((at, at + index.members[community]));
                at += index.members[community];
                ends[community] = at;
            }
        }
        for node in 0..index.count {
            let end = &mut ends[index.belongs[node]];
            *end -= 1;
            self.sorted[*end] = node;
        }
        bounds
    }

    /// The parts one community splits into.
    fn merge(&mut self, index: &Index, (start, stop): (usize, usize), random: &mut Random) -> Vec<usize> {
        let whole = index.belongs[self.sorted[start]];
        let mut total = 0.;
        for &node in &self.sorted[start..stop] {
            (self.belongs[node], self.joined[node]) = (node, false);
            (self.degrees[node], self.outside[node]) = (0., 0.);
            self.weights[node] = index.loops[node];
            total += index.loops[node] / 2.;
            for &(next, weight) in index.near(node) {
                self.degrees[node] += weight;
                if index.belongs[next] == whole {
                    total += weight;
                    self.outside[node] += weight;
                    self.weights[node] += weight;
                }
            }
        }
        let own = self.outside.clone();
        let holds = |outside: f64, weight: f64| outside >= weight * (total / 2. - weight);
        let first = start + random.below(stop - start);
        for step in 0..stop - start {
            let node = self.sorted[start + (first + step) % (stop - start)];
            if self.joined[node] || !holds(self.outside[node], self.weights[node]) {
                continue;
            }
            (self.weights[node], self.outside[node]) = (0., 0.);
            self.near.size = 0;
            self.near.set(node, 0.);
            let mut degree = 0.;
            for &(next, weight) in index.near(node).iter().filter(|(next, _)| index.belongs[*next] == whole) {
                degree += weight;
                self.near.add(self.belongs[next], weight);
            }
            let (mut best, mut most, mut sum) = (node, 0., 0.);
            for place in 0..self.near.size {
                let (community, shared) = (self.near.dense[place], self.near.values[place]);
                let weight = self.weights[community];
                if holds(self.outside[community], weight) {
                    let gain = shared - (degree + index.loops[node]) * weight / total;
                    if gain > most {
                        (best, most) = (community, gain);
                    }
                    if gain >= 0. {
                        sum += f64::exp(gain / 0.01);
                    }
                }
                self.sums[place] = sum;
            }
            let mut chosen = best;
            if sum < f64::MAX {
                let wanted = sum * random.unit();
                chosen = self.near.dense[self.sums[..self.near.size].partition_point(|sum| *sum < wanted)];
            }
            self.weights[chosen] += degree + index.loops[node];
            for &(next, _) in index.near(node).iter().filter(|(next, _)| index.belongs[*next] == whole) {
                self.outside[chosen] += if self.belongs[next] == chosen { -own[next] } else { own[next] };
            }
            if chosen != node {
                self.belongs[node] = chosen;
                self.joined[chosen] = true;
            }
        }
        self.near.size = 0;
        for &node in &self.sorted[start..stop] {
            self.near.set(self.belongs[node], 1.);
        }
        self.near.dense[..self.near.size].to_vec()
    }

    /// Goes on with a smaller network, whose nodes are the parts, still in their communities.
    fn shrink(&mut self, index: &mut Index, random: &mut Random) {
        let bounds = self.sort(index);
        let parts: Vec<Vec<usize>> = bounds.into_iter().map(|bounds| self.merge(index, bounds, random)).collect();
        let mut alone = HashMap::new();
        for node in (0..index.count).filter(|&node| self.belongs[node] == node) {
            alone.insert(node, index.isolate(node, self.degrees[node]));
        }
        for node in (0..index.count).filter(|&node| self.belongs[node] != node) {
            index.place(node, self.degrees[node], alone[&self.belongs[node]]);
        }
        let names = index.shrink();
        for part in parts {
            let mut nodes = part.iter().map(|community| names[&alone[community]]);
            if let Some(leader) = nodes.next() {
                for follower in nodes {
                    index.place(follower, index.degree(follower), leader);
                }
            }
        }
    }
}

/// The community of every node. Edges have two different ends.
pub(super) fn communities(count: usize, edges: &[(usize, usize, f64)], random: &mut Random) -> Vec<usize> {
    let mut index = Index::new(count, edges);
    let mut refine = Refine::new(count);
    let mut near = Sparse::new(count);
    loop {
        let mut moves = 0;
        let first = random.below(index.count);
        let mut queue: std::collections::VecDeque<usize> = (0..index.count).map(|step| (first + step) % index.count).collect();
        let mut waiting = vec![true; index.count];
        while let Some(node) = queue.pop_front() {
            waiting[node] = false;
            let own = index.belongs[node];
            let mut degree = 0.;
            near.size = 0;
            for &(next, weight) in index.near(node) {
                degree += weight;
                near.add(index.belongs[next], weight);
            }
            let mut most = index.gain(node, degree, near.get(own).unwrap_or(0.), own, true);
            let mut best = own;
            for place in (0..near.size).filter(|&place| near.dense[place] != own) {
                let community = near.dense[place];
                let gain = index.gain(node, degree, near.values[place], community, false);
                let better = if (gain - most).abs() < 1e-10 { best != own && community > best } else { gain > most };
                if better {
                    (best, most) = (community, gain);
                }
            }
            if most < 0. {
                best = index.isolate(node, degree);
                if best == own {
                    continue;
                }
            } else if best == own {
                continue;
            } else {
                index.place(node, degree, best);
            }
            moves += 1;
            for &(next, _) in index.near(node) {
                if index.belongs[next] != best && !waiting[next] {
                    waiting[next] = true;
                    queue.push_back(next);
                }
            }
        }
        if moves == 0 {
            index.shrink();
            break;
        }
        if index.members[..index.count].iter().all(|&members| members <= 1) {
            break;
        }
        refine.shrink(&mut index, random);
    }
    index.mapping
}
