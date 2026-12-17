use petgraph::algo::{kosaraju_scc, tarjan_scc};
use petgraph::visit::{
    IntoNeighbors, IntoNeighborsDirected, IntoNodeIdentifiers, NodeIndexable, Visitable,
};

/// Largest graph on which the recursive `tarjan_scc` is used.
///
/// It needs up to one stack frame per node: about 480 bytes in debug builds, and 100 in release
/// builds. At this limit that is at most a quarter of the 2 MiB stack of a spawned thread.
const MAX_RECURSIVE_NODES: usize = 1_000;

/// Computes the strongly connected components of a graph.
///
/// Tarjan's algorithm is faster, but recurses along paths, and overflows the stack on large graphs,
/// which aborts the process. Larger graphs are therefore left to Kosaraju's algorithm,
/// which keeps its own stack on the heap.
pub fn strongly_connected_components<G>(graph: G) -> Vec<Vec<G::NodeId>>
where
    G: IntoNodeIdentifiers + IntoNeighbors + IntoNeighborsDirected + NodeIndexable + Visitable,
{
    if graph.node_bound() <= MAX_RECURSIVE_NODES {
        tarjan_scc(graph)
    } else {
        kosaraju_scc(graph)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use petgraph::Graph;
    use std::collections::BTreeSet;

    /// Cycles of length 5, connected in a chain, followed by single nodes.
    fn chain_of_cycles(nodes: usize) -> Graph<(), ()> {
        let mut graph = Graph::new();
        let ids: Vec<_> = (0..nodes).map(|_| graph.add_node(())).collect();
        for pair in ids.windows(2) {
            graph.add_edge(pair[0], pair[1], ());
        }
        for cycle in ids[..nodes / 2].chunks_exact(5) {
            graph.add_edge(cycle[4], cycle[0], ());
        }
        graph
    }

    #[test]
    fn same_components_on_both_sides_of_the_limit() {
        for nodes in [
            MAX_RECURSIVE_NODES - 1,
            MAX_RECURSIVE_NODES,
            MAX_RECURSIVE_NODES + 1,
        ] {
            let graph = chain_of_cycles(nodes);
            let as_sets = |components: Vec<Vec<_>>| -> BTreeSet<BTreeSet<_>> {
                components
                    .into_iter()
                    .map(|component| component.into_iter().collect())
                    .collect()
            };
            let found = as_sets(strongly_connected_components(&graph));
            assert_eq!(found, as_sets(tarjan_scc(&graph)));
            assert_eq!(found, as_sets(kosaraju_scc(&graph)));
            assert_eq!(found.len(), nodes - nodes / 2 / 5 * 4);
        }
    }

    #[test]
    fn does_not_overflow_the_stack() {
        assert_eq!(
            strongly_connected_components(&chain_of_cycles(200_000)).len(),
            120_000
        );
    }
}
