//! Building a marked graph and computing its liveness must not recurse over the net.
//!
//! The nets below contain one long path. A recursive search overflows the stack on it, which aborts
//! the process (the test thread has 2 MiB).

use petrivet::net::builder::NetBuilder;
use petrivet::net::class::NetClass;
use petrivet::net::{Place, Transition};
use petrivet::system::PetriNet;
use petrivet::system::liveness::LivenessLevel;

/// Long enough to overflow 2 MiB with one stack frame per node. Not longer, because the dense
/// incidence matrix reserves 2 * |P| * |T| bytes (800 MB here).
const LENGTH: usize = 20_000;

/// A ring of `LENGTH` transitions. The place between the last and the first one is doubled,
/// so that the net is a marked graph and not a circuit.
fn ring() -> (NetBuilder, Vec<Place>, Vec<Transition>) {
    let mut b = NetBuilder::new();
    let places: Vec<Place> = (0..LENGTH).map(|_| b.add_place()).collect();
    let transitions: Vec<Transition> = (0..LENGTH).map(|_| b.add_transition()).collect();
    for i in 0..LENGTH {
        b.add_arc((places[i], transitions[i]));
        b.add_arc((transitions[i], places[(i + 1) % LENGTH]));
    }
    let double = b.add_place();
    b.add_arc((transitions[LENGTH - 1], double));
    b.add_arc((double, transitions[0]));
    (b, places, transitions)
}

#[test]
fn liveness_of_a_long_unmarked_ring() {
    let (b, _, _) = ring();
    let sys = PetriNet::new(b.build().unwrap(), []);
    assert_eq!(sys.class(), NetClass::MarkedGraph);
    assert_eq!(sys.liveness().call(), Some(LivenessLevel::L0));
}

/// An unmarked two-transition circuit feeds a long chain, whose second half starts behind a token:
/// everything before the token is dead, everything after it can fire once.
#[test]
fn liveness_downstream_of_a_short_unmarked_circuit() {
    let mut b = NetBuilder::new();
    let [p0, p1] = b.add_places();
    let [t0, t1] = b.add_transitions();
    b.add_arcs((p0, t0, p1));
    b.add_arcs((p1, t1, p0));
    let mut chain = vec![t1];
    let mut places = Vec::new();
    for _ in 0..LENGTH {
        let (p, t) = (b.add_place(), b.add_transition());
        b.add_arc((chain[chain.len() - 1], p));
        b.add_arc((p, t));
        places.push(p);
        chain.push(t);
    }
    let half = LENGTH / 2;
    let sys = PetriNet::new(b.build().unwrap(), [(places[half], 1)]);
    assert_eq!(sys.class(), NetClass::MarkedGraph);
    let level = |t| sys.liveness().of(t).call();
    assert_eq!(level(t0), Some(LivenessLevel::L0));
    assert_eq!(level(chain[half]), Some(LivenessLevel::L0));
    assert_eq!(level(chain[half + 1]), Some(LivenessLevel::L1));
    assert_eq!(level(chain[LENGTH]), Some(LivenessLevel::L1));
}

/// One token on the ring makes every transition live.
#[test]
fn liveness_of_a_long_marked_ring() {
    let (b, places, _) = ring();
    let sys = PetriNet::new(b.build().unwrap(), [(places[1], 1)]);
    assert_eq!(sys.liveness().call(), Some(LivenessLevel::L4));
}
