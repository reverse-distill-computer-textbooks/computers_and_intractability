//! Literal occurrences become vertices; compatibility defines graph edges.
type Literal = i8;
type Graph = (Vec<(usize, Literal)>, Vec<Vec<bool>>, usize);
fn reduce_cnf(clauses: &[&[Literal]]) -> Graph {
    let nodes: Vec<_> = clauses.iter().enumerate()
        .flat_map(|(i,c)| c.iter().map(move |&lit| (i,lit))).collect();
    assert!(!nodes.iter().any(|&(_,x)| x == 0));
    let edges = nodes.iter().map(|&(i,a)| nodes.iter().map(|&(j,b)| {
        i != j && i16::from(a) != -i16::from(b)
    }).collect()).collect();
    (nodes, edges, clauses.len())
}
fn find_clique(edges: &[Vec<bool>], target: usize) -> Option<Vec<usize>> {
    let mut stack = vec![(Vec::new(), (0..edges.len()).collect::<Vec<_>>())];
    while let Some((chosen, remaining)) = stack.pop() {
        if chosen.len() == target { return Some(chosen); }
        let need = target - chosen.len();
        if remaining.len() < need { continue; }
        for k in (0..=remaining.len()-need).rev() {
            let v = remaining[k];
            let mut next = chosen.clone();
            next.push(v);
            let tail = remaining[k+1..].iter().copied().filter(|&w| edges[v][w]).collect();
            stack.push((next, tail));
        }
    }
    None
}
fn check(clauses: &[&[Literal]]) {
    let satisfies = |values: &[bool]| {
        clauses.iter().all(|c| c.iter().any(|&x| values[usize::from(x.unsigned_abs())] == (x > 0)))
    };
    let oracle = (0..8).any(|bits| {
        let values = [false, bits & 1 != 0, bits & 2 != 0, bits & 4 != 0];
        satisfies(&values)
    });
    let (nodes, edges, target) = reduce_cnf(clauses);
    let clique = find_clique(&edges, target);
    assert_eq!(clique.is_some(), oracle, "{clauses:?}");
    if let Some(witness) = clique {
        let mut values = [false; 4];
        assert_eq!(witness.len(), target);
        for (i,&v) in witness.iter().enumerate() {
            assert!(witness[i+1..].iter().all(|&w| edges[v][w]));
            let x = nodes[v].1;
            values[usize::from(x.unsigned_abs())] = x > 0;
        }
        assert!(satisfies(&values));
    }
}
fn main() {
    let short: Vec<&[i8]> = vec![&[1], &[-1], &[2], &[-2], &[1,2], &[1,-2], &[-1,2], &[-1,-2]];
    let triple: Vec<_> = (0..8).map(|i| [
        if i & 1 == 0 {1} else {-1}, if i & 2 == 0 {2} else {-2},
        if i & 4 == 0 {3} else {-3}
    ]).collect();
    for pool in [short, triple.iter().map(|c| c.as_slice()).collect()] {
        for mask in 0..256 {
            let clauses: Vec<_> = pool.iter().copied().enumerate()
                .filter_map(|(i,c)| (mask & (1 << i) != 0).then_some(c)).collect();
            check(&clauses);
        }
    }
    check(&[&[]]);
    check(&[&[1,1,-1], &[-1], &[-1]]);
    println!("514 formulas checked against truth tables, with clique witnesses decoded");
}
