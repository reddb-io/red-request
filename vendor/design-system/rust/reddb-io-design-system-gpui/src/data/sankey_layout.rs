//! The web's `core/sankey-layout.ts`, which is d3-sankey: stages in columns, six rounds of
//! moving each towards its flows and apart from its neighbours.

/// A stage's place: its box, its weight, and the flows on each side.
#[derive(Clone, Debug, Default)]
pub(super) struct Node {
    pub x0: f64,
    pub x1: f64,
    pub y0: f64,
    pub y1: f64,
    pub value: f64,
    layer: usize,
    /// Links leaving the stage, and links entering it, from the top.
    out: Vec<usize>,
    into: Vec<usize>,
}

/// A flow's place: its height at each end, and its width.
#[derive(Clone, Debug, Default)]
pub(super) struct Link {
    pub source: usize,
    pub target: usize,
    value: f64,
    pub y0: f64,
    pub y1: f64,
    pub width: f64,
}

pub(super) struct Layout {
    pub nodes: Vec<Node>,
    pub links: Vec<Link>,
    height: f64,
    padding: f64,
}

const NODE_WIDTH: f64 = 12.;
const NODE_PADDING: f64 = 24.;
const ROUNDS: usize = 6;

impl Layout {
    /// Places `count` stages and their flows, (source, target, value), in a box. The flows
    /// must not go round in circles; see [`circular`].
    pub fn new(count: usize, flows: &[(usize, usize, f64)], width: f64, height: f64) -> Self {
        let (width, height) = (width.max(1.), height.max(1.));
        let links: Vec<Link> =
            flows.iter().map(|&(source, target, value)| Link { source, target, value, ..Default::default() }).collect();
        let mut nodes = vec![Node::default(); count];
        for (index, link) in links.iter().enumerate() {
            nodes[link.source].out.push(index);
            nodes[link.target].into.push(index);
        }
        for node in &mut nodes {
            let sum = |ids: &[usize]| ids.iter().map(|&id| links[id].value).sum::<f64>();
            node.value = sum(&node.out).max(sum(&node.into));
        }
        let mut layout = Self { nodes, links, height, padding: NODE_PADDING };
        let mut columns = layout.columns(width);
        let tallest = columns.iter().map(Vec::len).max().unwrap_or(1);
        // The stages of the fullest column keep half the height for themselves.
        layout.padding = NODE_PADDING.min(height / 2. / (tallest as f64 - 1.));
        layout.spread(&columns);
        for round in 0..ROUNDS {
            let alpha = 0.99f64.powi(round as i32);
            let beta = (1. - alpha).max((round + 1) as f64 / ROUNDS as f64);
            for layer in (0..columns.len().saturating_sub(1)).rev() {
                layout.relax(&mut columns[layer], false, alpha, beta);
            }
            for column in columns.iter_mut().skip(1) {
                layout.relax(column, true, alpha, beta);
            }
        }
        for node in &layout.nodes {
            let (mut leave, mut enter) = (node.y0, node.y0);
            for &id in &node.out {
                layout.links[id].y0 = leave + layout.links[id].width / 2.;
                leave += layout.links[id].width;
            }
            for &id in &node.into {
                layout.links[id].y1 = enter + layout.links[id].width / 2.;
                enter += layout.links[id].width;
            }
        }
        layout
    }

    /// How many lines of text stand beside each stage: its name and value, its name, or none.
    /// The two take 30 pixels, a name alone 14.
    pub fn lines(&self) -> Vec<usize> {
        let mut lines = vec![2; self.nodes.len()];
        let layers = self.nodes.iter().map(|node| node.layer + 1).max().unwrap_or(0);
        for layer in 0..layers {
            let mut column: Vec<(f64, usize)> = self
                .nodes
                .iter()
                .enumerate()
                .filter(|(_, node)| node.layer == layer)
                .map(|(index, node)| ((node.y0 + node.y1) / 2., index))
                .collect();
            column.sort_by(|a, b| a.0.total_cmp(&b.0));
            if column.windows(2).all(|pair| pair[1].0 - pair[0].0 >= 30.) {
                continue;
            }
            let mut last = f64::NEG_INFINITY;
            for (middle, index) in column {
                lines[index] = usize::from(middle - last >= 14.);
                if lines[index] > 0 {
                    last = middle;
                }
            }
        }
        lines
    }

    /// Each stage's column: how far it is from a start, and the last one without a way on.
    fn columns(&mut self, width: f64) -> Vec<Vec<usize>> {
        let count = self.nodes.len();
        let mut depth = vec![0; count];
        let mut current: Vec<usize> = (0..count).collect();
        for step in 0..=count {
            let mut next = Vec::new();
            for &node in &current {
                depth[node] = step;
                for &link in &self.nodes[node].out {
                    let target = self.links[link].target;
                    if !next.contains(&target) {
                        next.push(target);
                    }
                }
            }
            current = next;
        }
        let layers = depth.iter().max().map_or(0, |deepest| deepest + 1);
        let step = (width - NODE_WIDTH) / (layers as f64 - 1.);
        let mut columns = vec![Vec::new(); layers];
        for (index, node) in self.nodes.iter_mut().enumerate() {
            node.layer = if node.out.is_empty() { layers - 1 } else { depth[index] };
            node.x0 = if node.layer == 0 { 0. } else { node.layer as f64 * step };
            node.x1 = node.x0 + NODE_WIDTH;
            columns[node.layer].push(index);
        }
        columns
    }

    /// Stacks each column in the middle of the height, at one scale for every flow.
    fn spread(&mut self, columns: &[Vec<usize>]) {
        let scale = columns
            .iter()
            .map(|column| {
                let weight: f64 = column.iter().map(|&node| self.nodes[node].value).sum();
                (self.height - (column.len() as f64 - 1.) * self.padding) / weight
            })
            .fold(f64::INFINITY, f64::min);
        for column in columns {
            let mut y = 0.;
            for &node in column {
                let node = &mut self.nodes[node];
                node.y0 = y;
                node.y1 = y + node.value * scale;
                y = node.y1 + self.padding;
                for &link in &node.out {
                    self.links[link].width = self.links[link].value * scale;
                }
            }
            let room = (self.height - y + self.padding) / (column.len() as f64 + 1.);
            for (index, &node) in column.iter().enumerate() {
                self.shift(node, room * (index + 1) as f64);
            }
            for &node in column {
                self.sort_out(node);
                self.sort_into(node);
            }
        }
    }

    fn shift(&mut self, node: usize, by: f64) {
        self.nodes[node].y0 += by;
        self.nodes[node].y1 += by;
    }

    fn sort_out(&mut self, node: usize) {
        let mut ids = std::mem::take(&mut self.nodes[node].out);
        let top = |id: &usize| self.nodes[self.links[*id].target].y0;
        ids.sort_by(|a, b| top(a).total_cmp(&top(b)).then(a.cmp(b)));
        self.nodes[node].out = ids;
    }

    fn sort_into(&mut self, node: usize) {
        let mut ids = std::mem::take(&mut self.nodes[node].into);
        let top = |id: &usize| self.nodes[self.links[*id].source].y0;
        ids.sort_by(|a, b| top(a).total_cmp(&top(b)).then(a.cmp(b)));
        self.nodes[node].into = ids;
    }

    /// Moves a column's stages towards the flows that enter them, or that leave them.
    fn relax(&mut self, column: &mut [usize], entering: bool, alpha: f64, beta: f64) {
        for &node in column.iter() {
            let ids = if entering { self.nodes[node].into.clone() } else { self.nodes[node].out.clone() };
            let (mut sum, mut weight) = (0., 0.);
            for id in ids {
                let link = &self.links[id];
                let pull = link.value * (self.nodes[link.target].layer as f64 - self.nodes[link.source].layer as f64);
                sum += self.ideal(link.source, link.target, entering) * pull;
                weight += pull;
            }
            if weight > 0. {
                self.shift(node, (sum / weight - self.nodes[node].y0) * alpha);
                for id in self.nodes[node].into.clone() {
                    self.sort_out(self.links[id].source);
                }
                for id in self.nodes[node].out.clone() {
                    self.sort_into(self.links[id].target);
                }
            }
        }
        column.sort_by(|&a, &b| self.nodes[a].y0.total_cmp(&self.nodes[b].y0));
        self.part(column, beta);
    }

    /// The top of the target (or of the source) that would keep the flow between them level.
    fn ideal(&self, source: usize, target: usize, of_target: bool) -> f64 {
        let (from, to) = (&self.nodes[source], &self.nodes[target]);
        // The widths of the flows above this one at each end, and how many there are.
        let above = |ids: &[usize], other: usize, end: fn(&Link) -> usize| {
            ids.iter().map(|&id| &self.links[id]).take_while(|link| end(link) != other).fold((0., 0.), |(sum, count), link| (sum + link.width, count + 1.))
        };
        let (leaving, before_leaving) = above(&from.out, target, |link| link.target);
        let (entering, before_entering) = above(&to.into, source, |link| link.source);
        let half = |count: usize| (count as f64 - 1.) * self.padding / 2.;
        if of_target {
            from.y0 - half(from.out.len()) + leaving + before_leaving * self.padding - entering
        } else {
            to.y0 - half(to.into.len()) + entering + before_entering * self.padding - leaving
        }
    }

    /// Pushes a column's overlapping stages apart, outwards from the middle one.
    fn part(&mut self, column: &[usize], alpha: f64) {
        if column.is_empty() {
            return;
        }
        let middle = column.len() / 2;
        let (top, bottom) = (self.nodes[column[middle]].y0, self.nodes[column[middle]].y1);
        self.push_up(&column[..middle], top - self.padding, alpha);
        self.push_down(&column[middle + 1..], bottom + self.padding, alpha);
        self.push_up(column, self.height, alpha);
        self.push_down(column, 0., alpha);
    }

    fn push_down(&mut self, column: &[usize], mut y: f64, alpha: f64) {
        for &node in column {
            let by = (y - self.nodes[node].y0) * alpha;
            if by > 1e-6 {
                self.shift(node, by);
            }
            y = self.nodes[node].y1 + self.padding;
        }
    }

    fn push_up(&mut self, column: &[usize], mut y: f64, alpha: f64) {
        for &node in column.iter().rev() {
            let by = (self.nodes[node].y1 - y) * alpha;
            if by > 1e-6 {
                self.shift(node, -by);
            }
            y = self.nodes[node].y0 - self.padding;
        }
    }
}

/// Whether the flows return to a stage they left.
pub(super) fn circular(count: usize, flows: &[(usize, usize, f64)]) -> bool {
    let mut entering = vec![0; count];
    for &(_, target, _) in flows {
        entering[target] += 1;
    }
    let mut ready: Vec<usize> = (0..count).filter(|&node| entering[node] == 0).collect();
    let mut seen = 0;
    while let Some(node) = ready.pop() {
        seen += 1;
        for &(source, target, _) in flows {
            if source == node {
                entering[target] -= 1;
                if entering[target] == 0 {
                    ready.push(target);
                }
            }
        }
    }
    seen < count
}

#[cfg(test)]
mod tests {
    use super::*;

    /// d3-sankey 0.12.3's own numbers for these flows in 800 × 400.
    #[test]
    fn stages_and_flows_land_where_d3_puts_them() {
        let flows = [(0, 2, 40.), (1, 2, 25.), (1, 3, 30.), (2, 4, 50.), (2, 5, 15.), (3, 5, 20.), (0, 5, 10.)];
        let layout = Layout::new(6, &flows, 800., 400.);
        let near = |found: [f64; 3], wanted: [f64; 3]| {
            assert!(found.iter().zip(wanted).all(|(found, wanted)| (found - wanted).abs() < 0.01), "{found:?} is not {wanted:?}");
        };
        let nodes = [
            [0., 0., 179.05],
            [0., 203.05, 400.],
            [394., 10.86, 243.62],
            [394., 292.57, 400.],
            [788., 0., 179.05],
            [788., 203.05, 364.19],
        ];
        for (node, wanted) in layout.nodes.iter().zip(nodes) {
            near([node.x0, node.y0, node.y1], wanted);
        }
        let links = [
            [71.62, 82.48, 143.24],
            [247.81, 198.86, 89.52],
            [346.29, 346.29, 107.43],
            [100.38, 89.52, 179.05],
            [216.77, 265.71, 53.71],
            [328.38, 328.38, 71.62],
            [161.14, 220.95, 35.81],
        ];
        for (link, wanted) in layout.links.iter().zip(links) {
            near([link.y0, link.y1, link.width], wanted);
        }
    }

    #[test]
    fn a_crowded_column_keeps_half_the_height_and_only_the_names_that_fit() {
        let flows = |count: usize| (0..count).map(|index| (0, index + 1, if index == 0 { 40. } else { 1. })).collect::<Vec<_>>();
        let layout = |count: usize, height: f64| Layout::new(count + 1, &flows(count), 440., height);
        assert_eq!(layout(2, 344.).lines(), [2, 2, 2]);
        assert_eq!(layout(4, 120.).lines(), [2, 1, 1, 1, 1]);
        let crowded = layout(12, 92.);
        assert!(crowded.lines().contains(&0));
        assert!(crowded.nodes.iter().any(|node| node.y1 - node.y0 > 30.));
    }

    #[test]
    fn a_circle_is_not_a_flow() {
        assert!(!circular(3, &[(0, 1, 1.), (1, 2, 1.), (0, 2, 1.)]));
        assert!(circular(3, &[(0, 1, 1.), (1, 2, 1.), (2, 1, 1.)]));
    }
}
