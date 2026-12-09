"""Reduce CNF satisfiability to clique, then validate witnesses on tiny cases."""
from itertools import combinations

def reduce_cnf(clauses):
    vertices = [(i, literal) for i, c in enumerate(clauses) for literal in c]
    if any(literal == 0 for _, literal in vertices):
        raise ValueError("literals are nonzero signed variable IDs")
    edges = {(i,j) for i,j in combinations(range(len(vertices)), 2)
             if vertices[i][0] != vertices[j][0]
             and vertices[i][1] != -vertices[j][1]}
    return vertices, edges, len(clauses)

def find_clique(n, edges, target):
    # Explicit stack over candidate cliques. DFS branches only to larger IDs.
    stack = [((), tuple(range(n)))]
    while stack:
        chosen, remaining = stack.pop()
        if len(chosen) == target:
            return chosen
        need = target - len(chosen)
        for k in range(len(remaining) - need, -1, -1):
            v = remaining[k]
            tail = tuple(w for w in remaining[k+1:] if (v,w) in edges)
            stack.append((chosen + (v,), tail))
    return None

def check(clauses, variables):
    def satisfies(values):
        return all(any(values[abs(x)] == (x > 0) for x in c) for c in clauses)

    oracle = any(satisfies([False] + [bool(bits & 1 << i) for i in range(variables)])
                 for bits in range(1 << variables))
    nodes, edges, k = reduce_cnf(clauses)
    clique = find_clique(len(nodes), edges, k)
    assert (clique is not None) == oracle, clauses
    if clique is not None:
        assert len({nodes[i][0] for i in clique}) == k
        assert all((a,b) in edges for a,b in combinations(clique, 2))
        values = [False] * (variables + 1)
        for v in clique:
            lit = nodes[v][1]
            values[abs(lit)] = lit > 0
        assert satisfies(values)

if __name__ == "__main__":
    pools = [[(1,), (-1,), (2,), (-2,), (1,2), (1,-2), (-1,2), (-1,-2)],
             [(a,b,c) for a in (1,-1) for b in (2,-2) for c in (3,-3)]]
    for pool in pools:
        for mask in range(256):
            check([c for i,c in enumerate(pool) if mask & (1 << i)], 3)
    check([()], 3)
    check([(1,1,-1), (-1,), (-1,)], 3)
    print("514 formulas checked against truth tables, with clique witnesses decoded")
