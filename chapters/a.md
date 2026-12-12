# A · A map of hard problem families

*Selective study map to the 1979 catalog: covers its topic groups in order with fresh examples and cautions, not a reproduction of individual catalog entries. Examples clarify formulations, not blanket complexity classifications. Historical open problems should not be assumed still open.*

## Learning outcomes

- State three or more representative decision problems per topic group precisely (instance, question) and give their status.
- Name the nearest easy special case of a hard problem and the one feature (fixed parameter, structural restriction, unary numbers, preemption, dropped bound) that makes the difference.
- Tell weak from strong NP-completeness and recognise when a pseudo-polynomial algorithm can exist.
- Classify an unfamiliar problem: locate it on the map, prove membership, reduce from a well-chosen basic problem with both directions argued.
- Separate 1979 status from what is known now.

**Vocabulary.** NP-complete means under polynomial transformations. A number problem is *strongly* NP-complete if it stays NP-complete when all numbers are bounded by a polynomial in the input length (numbers in unary); an NP-complete problem with no numbers is automatically strong. A *pseudo-polynomial* algorithm is polynomial in the input length and the largest number's magnitude; unless P = NP, strongly NP-complete problems have none. NP-hard means at least as hard as all of NP under polynomial-time Turing reductions, with no membership claim.

Every reduction written out below, and the two algorithmic claims used in worked answers, was implemented in a throwaway python3 script and checked on hundreds of tiny instances, deciding source and target by brute force; they always agreed. That catches construction bugs; it is not a proof, so each reduction also gets a proof sketch. Companion labs: [clause to clique](../examples/clause_clique.py), [subset sum DP](../examples/subset_sum.py).

## A1 Graph structure as a constraint system

Draw vertices for objects and edges for relationships; then identify the exact witness. A triangle is a clique of size three but cannot be 2-coloured: different questions about one input. Below, G = (V, E) is a simple undirected graph, n = |V|, K an integer.

### A1.1 Cover the required objects or divide them into classes

In vertex cover a chosen endpoint must touch every edge (a three-leaf star needs only its centre); in colouring, adjacent vertices go to distinct classes (the star needs two). Decide whether overlap is permitted.

- **VERTEX COVER.** Instance: G, K. Question: is there V′ ⊆ V, |V′| ≤ K, containing an endpoint of every edge? NP-complete. Easy: bipartite graphs (minimum cover = maximum matching, König), trees.
- **INDEPENDENT SET / CLIQUE.** Are there K pairwise non-adjacent (adjacent) vertices? NP-complete. Easy: independent set in bipartite graphs; clique for fixed K (O(n^K)) or in planar graphs (cliques have ≤ 4 vertices).
- **GRAPH K-COLORABILITY.** Is there c: V → {1,…,K} with c(u) ≠ c(v) on every edge? NP-complete for each fixed K ≥ 3, even K = 3 on planar graphs of maximum degree 4. Easy: K = 2 (bipartiteness by BFS).
- **DOMINATING SET.** Is there D, |D| ≤ K, with every vertex in D or adjacent to D? NP-complete (proved in A14.2). Easy: trees.

**Reduction idea (3SAT to VERTEX COVER).** An edge xᵢ–¬xᵢ per variable, a triangle per clause with each corner joined to its literal's vertex, K = n_vars + 2m. A cover needs one end of each variable edge and two corners per triangle, so a size-K cover has exactly that shape; the uncovered corner forces its literal into the cover ("true"). Conversely take the true literals plus two corners per triangle, leaving out one whose literal is true. Size 2n + 3m. The complement of a cover is an independent set, so the same graph gives INDEPENDENT SET with threshold |V| − K and CLIQUE in the complement graph.

### A1.2 Find a structure inside a graph or add one around it

A square with one diagonal contains a triangle; removing the diagonal destroys it. Say whether a subgraph must be induced and whether a supergraph may add vertices.

- **SUBGRAPH ISOMORPHISM.** Instance: G, H. Does G contain a subgraph isomorphic to H? NP-complete. Easy: H fixed; G and H both trees.
- **HAMILTONIAN CIRCUIT.** Is there a cycle through every vertex exactly once? NP-complete, even for planar cubic 3-connected graphs. Easy neighbour: an Euler circuit (every *edge* once) exists iff the edges are connected and all degrees are even.
- **CHORDAL GRAPH COMPLETION.** Can ≤ K edges be added to leave no chordless cycle of length ≥ 4? Open in 1979; NP-complete (Yannakakis, 1981). Easy: K = 0 (chordality is linear-time testable).

**Reduction idea (restriction).** SUBGRAPH ISOMORPHISM contains CLIQUE (H complete on K vertices) and HAMILTONIAN CIRCUIT (H an n-cycle); the embedding is the certificate.

### A1.3 Choose an order instead of a subset

Bandwidth places vertices on a line and measures the longest edge; a path laid along itself has bandwidth 1. Separate a feasible order from the objective computed from it.

- **BANDWIDTH.** Is there a bijection f: V → {1,…,n} with |f(u) − f(v)| ≤ K on every edge? NP-complete, even for trees of maximum degree 3. Easy: K fixed (polynomial, Saxe 1980); K = 1 means a disjoint union of paths.
- **FEEDBACK ARC SET.** Instance: digraph D, K. Can ≤ K arcs be removed to make D acyclic (an order with ≤ K backward arcs)? NP-complete. Easy: D acyclic; planar digraphs.
- **HAMILTONIAN PATH** is an ordering question too. NP-complete; easy on DAGs (yes iff consecutive vertices of a topological order are joined by arcs).

### A1.4 Specify which relationships a mapping preserves

A homomorphism preserves edges but may merge vertices: a 4-cycle maps onto one edge, but is not isomorphic to it. Check preservation, injectivity, surjectivity and preservation of non-edges separately.

- **GRAPH ISOMORPHISM.** Is there a bijection mapping edges to edges and non-edges to non-edges? Open in 1979 and still neither known in P nor NP-complete; quasipolynomial algorithm (Babai, 2015); NP-completeness would collapse the polynomial hierarchy to its second level. Easy: trees, planar graphs.
- **H-COLORING** (homomorphism to a fixed H). In P if H is bipartite or has a loop, NP-complete otherwise (Hell–Nešetřil, 1990). H = K₃ is 3-colourability, a restriction proof.

### A1.5 Name graph variants precisely

A local property can interact with a global bound: P₃ and a triangle both have one-vertex dominating sets but need different numbers of colours. Restrictions act differently on different problems:

| Problem | general | planar | bipartite |
|---|---|---|---|
| VERTEX COVER | NP-complete | NP-complete (max degree 3) | P |
| 3-COLORABILITY | NP-complete | NP-complete (max degree 4) | trivial |
| CLIQUE | NP-complete | P | P |
| HAMILTONIAN CIRCUIT | NP-complete | NP-complete | NP-complete |
| MAX CUT | NP-complete | P | trivial (unit weights) |

Also open in 1979: GRAPH GENUS (NP-complete, Thomassen 1989; genus 0 is linear-time planarity testing) and CHROMATIC INDEX (NP-complete, Holyer 1981, even 3 colours on cubic graphs; Vizing pins the answer to Δ or Δ + 1).

**Reduction idea (3SAT to 3-COLORABILITY), component design.** Palette triangle T, F, B; a triangle xᵢ, ¬xᵢ, B per variable. OR gadget on p, q: u adjacent to p, w adjacent to q, triangle u, w, o; o can be T iff p or q is T, and must be F if both are F. For clause (a ∨ b ∨ c): o₁ = OR(a, b), o₂ = OR(o₁, c), and o₂ joined to F and B. Six vertices per clause.

## A2 Build or operate a network under a budget

Separate building links, demanding resilience and routing over existing links: a triangle survives losing any edge, a spanning tree of it does not.

### A2.1 Add requirements to a spanning structure

Minimum spanning tree is polynomial; a degree cap of 2 turns the tree into a path. Recheck added requirements before transferring results.

- **DEGREE-CONSTRAINED SPANNING TREE.** Instance: G, K. Is there a spanning tree with all degrees ≤ K? NP-complete for each fixed K ≥ 2 (K = 2 is HAMILTONIAN PATH, a restriction). Easy: no degree bound.
- **STEINER TREE IN GRAPHS.** Instance: G, integer edge weights, terminals R, bound B. Is there a subtree containing R of weight ≤ B? Strongly NP-complete (hard with unit weights). Easy: R = V (MST), |R| = 2 (shortest path), |R| fixed (Dreyfus–Wagner DP).

### A2.2 Specify what must be separated

Cutting a star's leaf edge disconnects it but does not balance it. Unrestricted and balanced cuts have different feasible sets.

- **MAX CUT.** Instance: G, weights, K. Is there V₁ ∪ V₂ = V with crossing weight ≥ K? NP-complete, even unweighted. Easy: planar graphs. Its mirror, MIN CUT, is in P (max-flow).
- **MINIMUM BISECTION.** Halves of size n/2 with ≤ K crossing edges? NP-complete: the balance constraint alone makes min cut hard.

### A2.3 Routes may compete or form long tours

A 4-cycle has a tour; delete an edge and only a spanning path remains. State whether return is required.

- **TRAVELING SALESMAN.** Instance: integer distances d(i, j), bound B. Is there a tour of length ≤ B? Strongly NP-complete. Easy: Euclidean points in convex position (hull order is optimal: optimal tours never self-cross). Caution: exact Euclidean TSP is NP-hard but not known to be in NP (comparing sums of square roots).
- **LONGEST PATH.** Simple s–t path with ≥ K edges? NP-complete (Problem 7 of A17). Easy: DAGs.
- **SHORTEST WEIGHT-CONSTRAINED PATH.** s–t path with length ≤ L and weight ≤ W? NP-complete but pseudo-polynomial. Easy: one criterion (Dijkstra).

**Reduction idea (HAMILTONIAN CIRCUIT to TSP).** d(i, j) = 1 on edges, 2 otherwise, B = n. A tour of length ≤ n uses only length-1 legs, i.e. edges of G, so it is a Hamiltonian circuit, and conversely. All numbers ≤ 2, hence strong NP-completeness.

### A2.4 Distinguish flow from indivisible choices

Two unit shipments fit two parallel unit links; one indivisible two-unit shipment does not. Specify divisibility and the number of commodities.

- **Integral single-commodity flow:** P (integrality theorem). **TWO-COMMODITY INTEGRAL FLOW** (meet demands R₁, R₂ with combined arc flow ≤ capacity): NP-complete even with unit capacities; fractional multicommodity flow is an LP, hence P.
- **DISJOINT PATHS** for k terminal pairs: NP-complete with k in the input; polynomial for fixed k in undirected graphs (Robertson–Seymour, 1995); NP-complete for k = 2 in digraphs.

### A2.5 Other choices in network layout

Geometry changes the problem: rectilinear Steiner tree is NP-complete; Euclidean Steiner tree is NP-hard with the same square-root membership issue as Euclidean TSP. Planarity helps MAX CUT but not HAMILTONIAN CIRCUIT.

## A3 Reason with families of subsets

For U = {a,b,c}, the sets {a,b} and {b,c} cover U but do not partition it. Write down universe, overlap and coverage rules together.

### A3.1 Cover, intersect, or split sets

Picking element b hits both sets; picking both sets covers U; splitting needs every set to straddle the two sides. Say whether you choose elements or sets.

- **3-DIMENSIONAL MATCHING.** Instance: disjoint W, X, Y of size q, M ⊆ W × X × Y. Do q triples of M cover every element exactly once? NP-complete. Easy: two dimensions (bipartite matching).
- **EXACT COVER BY 3-SETS.** |X| = 3q, collection of 3-subsets: does a subcollection cover each element exactly once? NP-complete. Easy: 2-subsets (general matching, Edmonds).
- **SET COVER.** Do ≤ K sets have union U? NP-complete. Easy: sets of size ≤ 2 (edge cover via matching).
- **HITTING SET.** Is there U′, |U′| ≤ K, meeting every set? NP-complete *even with 2-element sets* (that is VERTEX COVER). Easy: intervals on a line (greedy by right end).
- **SET SPLITTING.** Can U be 2-coloured so no set is monochromatic? NP-complete with 3-element sets; 2-element sets is bipartiteness.

**Reduction idea (NAE-3SAT to SET SPLITTING).** NAE-3SAT (every clause gets a true and a false literal) is NP-complete. Universe: the 2n literals; sets {xᵢ, ¬xᵢ} force complementary literals apart, so one side is "true"; each clause is a set, split iff not all-equal.

### A3.2 Account for the weight of choices

One set of cost 9 can lose to two of costs 3 and 4. When numbers enter, separate bit-length polynomial from pseudo-polynomial.

- **PARTITION.** Positive integers a₁…aₙ: can they split into two equal-sum halves? NP-complete, not strongly: reachable-sums DP in O(n·S).
- **3-PARTITION.** 3m integers with B/4 < aᵢ < B/2 summing to mB: m triples each of sum B? Strongly NP-complete. Easy: m fixed.
- **WEIGHTED SET COVER:** NP-complete; greedy (cheapest per new element) is within H(k) = 1 + 1/2 + … + 1/k of optimal.

**Reduction idea.** The standard 3DM to PARTITION proof (Chapter 3) writes each triple as a number with one digit block per element in a base where sums never carry. The numbers are exponentially large, which is why PARTITION is only weakly NP-complete.

## A4 Model the layout and use of information

Storage problems pair a representation with an operation cost; compact is not automatically cheap to query. Fix both before comparing plans.

### A4.1 Place indivisible objects within limits

Capacity 8: sizes 5, 4, 4 fit in two bins, but three 5s need three bins although they total only 15.

- **BIN PACKING.** Sizes sᵢ, capacity C, K bins: does everything fit? Strongly NP-complete (3-PARTITION is the case K = m, C = B). Easy: all sizes > C/3 (bins = n − maximum matching on fitting pairs); K = 2 is pseudo-polynomial. First-fit decreasing uses ≤ (11/9)·OPT + 4 bins.
- **SHORTEST COMMON SUPERSEQUENCE.** Strings w₁…w_k, K: a string of length ≤ K containing each wᵢ as a subsequence? NP-complete with k in the input; DP for fixed k. LONGEST COMMON SUBSEQUENCE behaves the same way.

### A4.2 Specify what the encoding preserves

Run-length coding shrinks AAAAAB and expands ABAB. Symbol-wise optimal prefix codes are easy (Huffman); optimal "macro" compression with pointers to repeated substrings was shown NP-complete for many schemes by Storer and Szymanski. The representation family decides.

### A4.3 Balance retrieval design against maintenance

A materialised result speeds one query and costs space and updates; classify the specific design question.

- **MINIMUM CARDINALITY KEY.** Attributes A, functional dependencies F, M: is there K ⊆ A, |K| ≤ M, whose closure is A? NP-complete (Lucchesi–Osborn, 1978). Easy: testing a given superkey (closure); finding *some* minimal key (drop attributes greedily). Minimal is easy, minimum is hard.
- **PRIME ATTRIBUTE NAME** (is x in some minimal key?): NP-complete.

**Reduction idea (VERTEX COVER to MINIMUM KEY).** Attributes: vertices and edges. Dependencies: v → {edges at v} for each v, and {all edges} → {all vertices}; M = K. A cover derives all edges, then all vertices. Conversely, swap each edge attribute in a key for an endpoint (closure only grows); an edge with neither endpoint chosen could never be derived (vertices become derivable only after every edge is), so the key is a cover.

## A5 Choose schedules under explicit resource rules

A schedule certificate lists processor, start time and any interruptions. Always check preemption and the objective.

### A5.1 Order tasks on a single machine

Jobs of lengths 2 and 4 with common deadline 6 can run in either order; a deadline of 2 on the first forces it.

- **SEQUENCING WITH RELEASE TIMES AND DEADLINES.** Jobs (pⱼ, rⱼ, dⱼ): a non-preemptive schedule starting each job at ≥ rⱼ and ending by dⱼ? Strongly NP-complete. Easy: equal releases (earliest deadline first), preemption allowed, or unit lengths.
- **TARDY JOBS.** Minimising the number of late jobs: P (Moore–Hodgson). Weighted version: NP-complete, pseudo-polynomial.
- **WEIGHTED COMPLETION TIME** ∑wⱼCⱼ: P by Smith's ratio rule; NP-complete with arbitrary precedence.

**Reduction idea (equal-sum partition to release/deadline sequencing).** From a₁…aₙ, m, B with ∑aᵢ = mB (contains 3-PARTITION, so strongly NP-complete): jobs aᵢ with window [0, m(B+1) − 1], plus m − 1 unit separators, the i-th with window [iB + i − 1, iB + i]. Total length equals the horizon, so no idle time; separators sit in fixed slots and the other jobs must fill m gaps of length exactly B. Numbers stay polynomial in mB, so strong hardness transfers.

### A5.2 Distribute work among processors

Lengths 5, 4, 3 fit makespan 7 on two machines as 5 | 4+3.

- **MULTIPROCESSOR SCHEDULING.** Lengths pⱼ, m identical machines, D: all loads ≤ D? Strongly NP-complete with m in the input; fixed m pseudo-polynomial; m = 2, D = S/2 is PARTITION. Easy: preemption (optimum max(max pⱼ, ∑pⱼ/m), McNaughton's wrap-around). LPT is within 4/3 − 1/(3m).
- **UNIT JOBS WITH PRECEDENCE.** Makespan ≤ D on m machines? NP-complete with m in the input (Ullman, 1975). Easy: m = 2 (Coffman–Graham), forests for any m (Hu). m = 3 was open in 1979 and still is.

### A5.3 Respect successive operations across workstations

A job cannot occupy two workstations at once; other jobs may overlap on different machines. Check machine conflicts and within-job order separately.

- **FLOW SHOP** makespan: 2 machines P (Johnson's rule); 3 machines strongly NP-complete. **OPEN SHOP:** 2 machines P, 3 NP-complete. **JOB SHOP:** strongly NP-hard already for 2 machines.

### A5.4 Read the variant's exact timing contract

Same jobs, one machine: releases all 0 → sort by deadline; arbitrary releases with preemption → preemptive EDF; without preemption → strongly NP-complete. Classify by machine environment, job features (releases, deadlines, precedence, preemption, unit lengths) and objective.

## A6 Add discrete restrictions to optimization

With binary x, 2x ≤ 1 allows only 0, while the relaxation admits 1/2: relaxations bound, they do not prove integer feasibility.

- **0-1 INTEGER PROGRAMMING.** Integer A, b: is there x ∈ {0,1}ⁿ with Ax ≤ b? Strongly NP-complete. Easy: totally unimodular A (LP vertices integral).
- **INTEGER PROGRAMMING** over nonnegative integers: NP-complete; membership needs the fact that some solution, if any, has polynomially many bits. Easy: fixed number of variables (Lenstra, 1983).
- **KNAPSACK.** Sizes, values, capacity B, target K: subset with size ≤ B and value ≥ K? NP-complete, not strongly: DP in O(nB); FPTAS (Ibarra–Kim, 1975).
- **LINEAR PROGRAMMING.** Open in 1979 (in NP ∩ co-NP); P (Khachiyan, 1979). **QUADRATIC PROGRAMMING:** NP-hard; polynomial when convex.

**Reduction ideas.** 3SAT to 0-1 IP: clause (x₁ ∨ ¬x₂ ∨ x₃) becomes x₁ + (1 − x₂) + x₃ ≥ 1, i.e. −x₁ + x₂ − x₃ ≤ 0; 0-1 solutions are exactly satisfying assignments. PARTITION to KNAPSACK: sizes = values = aᵢ, B = K = S/2 (odd S: fixed no instance); the same instance gives SUBSET SUM with target S/2 and two-machine scheduling with D = S/2.

## A7 Inspect binary encodings of numbers

Inputs are written in binary, so a loop to N is exponential in the input length. Track representation and domain.

### A7.1 Verify a divisor or modular relationship

Checking a proposed divisor is easy; finding one is a different question. State the range of admissible answers.

- **COMPOSITE NUMBER.** Is N composite? 1979: in NP ∩ co-NP (Pratt's primality certificates), not known in P. Now P (Agrawal–Kayal–Saxena, 2002); factoring still has no known polynomial algorithm.
- **QUADRATIC CONGRUENCES.** a, b, c: is there 0 < x < c with x² ≡ a (mod b)? NP-complete (Manders–Adleman, 1978). Easy: no bound on x and b prime (Euler's criterion by fast exponentiation). The bound creates the hardness.

### A7.2 Test a proposed solution against all equations

(3, 2) solves x + y = 5, x − y = 1. Changing the domain changes the problem.

- Linear Diophantine systems over ℤ: P (Hermite/Smith normal form; ax + by = c iff gcd(a, b) | c). Over nonnegative integers: INTEGER PROGRAMMING, NP-complete.
- **QUADRATIC DIOPHANTINE EQUATIONS** (positive x, y with ax² + by = c): NP-complete. General Diophantine equations: undecidable (Matiyasevich, 1970).

### A7.3 Translate symbolic conditions into verifiable ones

Fix operands, field and bounds first. Determinant: P. Permanent: #P-complete to compute (Valiant, 1979), yet "is the permanent of a 0-1 matrix positive?" is bipartite perfect matching, in P. Permutation group membership: P (Sims; Furst–Hopcroft–Luks, 1980). Number-theoretic hardness proofs typically encode SUBSET SUM or 3SAT digits via the Chinese remainder theorem.

## A8 Distinguish a solution sequence from a strategy

A puzzle asks for one move sequence; a game asks for a strategy against every reply, so one winning line is no certificate.

- **GENERALIZED GEOGRAPHY.** Digraph, token on a start vertex; players alternately move it to an unvisited out-neighbour; the player unable to move loses. Does player 1 win? PSPACE-complete (Schaefer, 1978). Easy: undirected graphs.
- **GENERALIZED HEX.** Players claim vertices; one tries to complete an s–t path, the other to block. PSPACE-complete (Even–Tarjan, 1976). Easy neighbour: the edge version (Shannon switching game) is in P.
- **n × n board games:** checkers and Go PSPACE-hard; with unbounded play chess, Go (Japanese ko) and checkers are EXPTIME-complete, provably not in P.
- **Sliding puzzles:** solvability is a parity test; a solution of ≤ K moves is NP-complete.

**Reduction idea (QBF to GEOGRAPHY).** For ∃x₁∀x₂…∃x_k φ (k odd, φ in CNF): diamond per variable, tᵢ → Tᵢ, Fᵢ → dᵢ → tᵢ₊₁, and d_k → c, start at t₁. Whoever leaves tᵢ picks xᵢ and also leaves dᵢ, so choosers alternate starting with player 1. From c player 2 picks a clause vertex; player 1 picks a literal vertex in it, with an arc to Tᵢ (literal xᵢ) or Fᵢ (literal ¬xᵢ). A true literal's target is already visited, so player 2 is stuck; a false one lets player 2 move there, and player 1 is stuck since dᵢ is visited. Player 1 wins iff the formula is true.

## A9 Formalize choices as formulas

Satisfiable is not valid: keep quantifiers explicit.

### A9.1 Use assignments as propositional witnesses

(p ∨ q) ∧ ¬p is satisfied by p = 0, q = 1 and falsified by p = q = 0. One assignment proves satisfiability; one counterassignment refutes validity.

- **SAT / 3SAT.** CNF formula: is it satisfiable? NP-complete. Easy: 2SAT (linear time: unsatisfiable iff x and ¬x share a strongly connected component of the implication graph ¬a → b, ¬b → a); Horn-SAT (unit propagation).
- **NAE-3SAT, ONE-IN-THREE 3SAT:** NP-complete even without negations. Schaefer's dichotomy (1978): each Boolean constraint language gives P or NP-complete.
- **MAX 2SAT** (≥ K clauses satisfiable?): NP-complete although 2SAT is easy.

**Reduction idea (SAT to 3SAT).** (a) → four clauses (a ∨ ±y ∨ ±z); (a ∨ b) → (a ∨ b ∨ y) ∧ (a ∨ b ∨ ¬y); (l₁ ∨ … ∨ l_k), k ≥ 4 → (l₁ ∨ l₂ ∨ y₁), (¬y₁ ∨ l₃ ∨ y₂), …, (¬y_{k−3} ∨ l_{k−1} ∨ l_k), fresh y's per clause. If lⱼ is true, set y's left of it true, right of it false; if all lᵢ are false, the chain forces every y true and the last clause fails.

### A9.2 Track logical syntax and the requested inference

Consequence (every model of the premises satisfies the conclusion) differs from consistency.

- **TAUTOLOGY:** co-NP-complete. DNF satisfiability is trivial, DNF tautology co-NP-complete.
- **QBF:** PSPACE-complete (Stockmeyer–Meyer, 1973); bounded alternation gives the polynomial hierarchy.
- **Minimum equivalent DNF:** Σ₂ᵖ-complete (Umans, 2001). First-order validity: undecidable.

## A10 Use the representation as part of the problem

The same regular language can have descriptions of wildly different sizes; state the input representation.

### A10.1 Do not confuse acceptance with a question about machines

Running a DFA on a word is one step per symbol; questions about several machines are different tasks.

- **DFA equivalence, minimisation:** P. **NFA / regular expression inequivalence and non-universality:** PSPACE-complete (Meyer–Stockmeyer, 1972); inequivalence drops to NP-complete for expressions without star (finite languages).
- **FINITE-STATE AUTOMATA INTERSECTION.** DFAs A₁…A_k: a string accepted by all? PSPACE-complete with k in the input (Kozen, 1977). Easy: fixed k (product automaton, ∏|Qᵢ| states).
- **MINIMUM INFERRED DFA.** Positive and negative sample strings, K: a DFA with ≤ K states consistent with them? NP-complete (Gold; Angluin).

**Reduction idea (3SAT to DFA intersection, NP-hardness).** A length-n binary string is an assignment. Per clause, a DFA with states (position, satisfied-yet) plus a dead state accepts exactly the length-n strings satisfying it (2n + 3 states). A common accepted string is a satisfying assignment.

### A10.2 Distinguish a string from an entire language

CFG membership: P (CYK, O(|w|³·|G|)); CFG emptiness: P; CFG universality: undecidable. Context-sensitive membership: PSPACE-complete. Regular expressions with squaring push non-universality above PSPACE.

## A11 Formalize when a program change counts as better

Shorter code can be slower; a decision version needs a target machine, allowed transformations and an acceptance criterion.

### A11.1 Map computations to machine resources

Two registers force a spill when three values are live at once.

- **REGISTER SUFFICIENCY.** Expression DAG, K: evaluate without recomputation using ≤ K registers? NP-complete (Sethi, 1975). Easy: expression trees (Sethi–Ullman labelling).
- **Code generation for DAGs:** NP-complete; for trees, dynamic programming.
- **Register assignment with given live sets:** as hard as colouring. Easy: straight-line code (interval live ranges; registers needed = maximum number simultaneously live).

**Reduction idea (K-COLORABILITY to register assignment).** One variable per vertex; per edge uv a program point where exactly u and v are live; a private point per variable. Variables conflict iff adjacent, so K registers suffice iff G is K-colourable. Chaitin et al. (1981) showed real programs with branches can realise every graph.

### A11.2 Separate abstract program schemes from executions

Real program equivalence is undecidable (Rice's theorem). With a fixed dependency DAG, every valid reordering is a topological order (easy to check); the best order is REGISTER SUFFICIENCY (hard).

## A12 Use the same checklist outside familiar categories

Any application needs a formal input, a yes condition and a bounded witness; test a yes and a no case.

- **BETWEENNESS.** Triples (a, b, c): a linear order with each b between its a and c? NP-complete (Opatrny, 1979). Easy: "a before b" constraints (topological sort).
- **LINEAR CODE DECODING.** Binary H, s, w: binary x with Hx = s and ≤ w ones? NP-complete (1978). Easy: no weight bound (Gaussian elimination over GF(2)).
- **CLUSTERING.** Integer distances, k, B: ≤ k clusters with all within-cluster distances ≤ B? NP-complete for k ≥ 3; k = 2 is 2-colouring the "too far" graph.
- **BOUNDED TILING** (n in unary): NP-complete; n in binary: NEXP-complete; whole plane: undecidable. Easy: a 1 × n strip (walk in a digraph).

**Reduction idea (3-COLORABILITY to CLUSTERING, k = 3).** d = 2 on edges, 1 elsewhere, B = 1: clusters of diameter ≤ 1 are independent sets, so three clusters are a 3-colouring.

## A13 Treat open status as historical metadata

Open in 1979 does not mean open now. Problems the book presents as open include:

| Problem (open in 1979) | Status now |
|---|---|
| Graph isomorphism | still open; quasipolynomial (Babai, 2015) |
| Subgraph homeomorphism, fixed pattern | P (Robertson–Seymour, 1995) |
| Graph genus | NP-complete (Thomassen, 1989) |
| Chordal graph completion | NP-complete (Yannakakis, 1981) |
| Chromatic index | NP-complete (Holyer, 1981) |
| Spanning tree parity | P (linear matroid parity, Lovász, 1980) |
| Partial order dimension | NP-complete for dimension ≥ 3 (Yannakakis, 1982) |
| 3-processor unit-time precedence scheduling | still open |
| Linear programming | P (Khachiyan, 1979) |
| Total unimodularity | P (Seymour, 1980) |
| Composite number | P (AKS, 2002) |
| Minimum weight triangulation | NP-hard (Mulzer–Rote, 2006) |

Five became hard, five easy, two remain open. Membership in NP ∩ co-NP was a good hint of a polynomial algorithm, not a proof.

## A14 Classify a new problem using the map

### A14.1 The procedure

1. **Formalise:** instance, yes/no question, threshold; note the numbers and their encoding.
2. **Upper bound:** certificate and polynomial verifier (NP), a space bound (PSPACE), or an algorithm. Watch for huge or irrational certificates.
3. **Locate the family** and the nearest named problem.
4. **Hunt for the easy neighbour first:** fixed parameter, trees/bipartite/planar/intervals, small numbers, preemption.
5. **Reduce** from the closest basic problem: restriction, then local replacement, then component design; prove both directions and polynomial size.
6. **Weak or strong:** polynomially bounded numbers from a strong source give strong hardness; a pseudo-polynomial algorithm rules strong hardness out unless P = NP.
7. **Brute-force toy instances**, then state the result with its exact scope.

### A14.2 Worked classification 1: placing service depots

*Problem.* Can depots go at ≤ K road junctions so every junction has a depot or a road to one? Formally: G, K; is there D, |D| ≤ K, dominating G? This is DOMINATING SET.

*Membership.* Check |D| ≤ K and every neighbourhood: O(|V| + |E|).

*Source and construction.* Edge covering is closest: reduce from VERTEX COVER. Delete isolated vertices (never needed in a cover). For each edge uv add a vertex w_uv adjacent to u and v; keep K. G′ has |V| + |E| vertices and 3|E| edges.

*Forward.* A cover C, |C| ≤ K: each w_uv sees u or v in C; each original x has an edge xy, and x ∈ C or y ∈ C is adjacent to x. So C dominates G′.

*Backward.* A dominating D, |D| ≤ K: replace each w_uv ∈ D by u (or drop it if u ∈ D). N[w_uv] = {w_uv, u, v} ⊆ N[u], so the new D′ ⊆ V still dominates and |D′| ≤ K. Each w_uv is dominated by u or v ∈ D′, so D′ covers every edge.

*Tiny check.* The 4-cycle 1–2–3–4 has cover {1, 3}: (G, 2) yes, (G, 1) no. G′ has 8 vertices and 12 edges; {1, 3} dominates, and no single vertex does (vertex 1 misses 3, w₂₃, w₃₄). The brute-force checker agreed here and on 400 random graphs.

*Verdict.* NP-complete, strongly (no numbers); trees remain easy.

### A14.3 Worked classification 2: loading trucks, three variants

Packages of integer weight go on trucks of capacity B.

(a) **Two trucks.** In NP (the assignment). With B = S/2 it is exactly PARTITION, so NP-complete. Pseudo-polynomial: compute reachable subset sums in O(nB) and accept iff one lies in [S − B, B]. Example 7, 5, 4, 3, 3 (S = 22), B = 11: {7, 4} and {5, 3, 3}. Verdict: NP-complete, not strongly.

(b) **m trucks, m in the input.** BIN PACKING; restriction from 3-PARTITION (m trucks, capacity B, weights in (B/4, B/2) summing to mB) keeps the numbers, so strong hardness transfers. Verdict: strongly NP-complete.

(c) **All weights > B/3.** At most two packages per truck, so trucks = n − maximum matching on pairs with sum ≤ B (Edmonds). Example B = 30, weights 16, 14, 12, 18, 11: total 71 > 60 forces 3 trucks; at most 2 disjoint pairs exist (16+14, 18+12), giving 5 − 2 = 3. Verdict: P (formula checked against brute force on 150 instances).

## A15 Common mistakes

- Reducing the wrong way: reducing X *to* SAT only shows X ∈ NP.
- Skipping membership (games, integer programming, Euclidean problems).
- Thinking a special case of a hard problem is hard (bipartite vertex cover is easy); only generalisations inherit hardness.
- "Small sets are easy": SET COVER with 2-sets is easy, HITTING SET with 2-sets is VERTEX COVER.
- Calling an O(nB) DP polynomial, or hoping for one for BIN PACKING.
- Mixing edge and vertex versions (Euler vs Hamilton, edge vs vertex Shannon game, edge vs vertex colouring) or min and max (min cut vs max cut, shortest vs longest path, 2SAT vs MAX 2SAT).
- Ignoring the representation (DFA vs NFA, unary vs binary n).
- Quoting 1979 status as current (A13).
- Proving one direction only; unintended target witnesses hide in the backward direction.

## A16 Cheat sheet: most-used hard problems by family

| Family | Problem | Status | Easy neighbour | Good source for |
|---|---|---|---|---|
| Logic | 3SAT | NP-c | 2SAT, Horn | gadget proofs |
| Logic | NAE-3SAT, 1-in-3 SAT | NP-c | 2-literal versions | splits, exact choices |
| Logic | QBF | PSPACE-c | bounded alternation | games, automata |
| Graphs | VC / IS / CLIQUE | NP-c | bipartite; fixed K | covering, conflicts |
| Graphs | HAM. CIRCUIT / PATH | NP-c | Euler circuit; DAG | tours, orders |
| Graphs | 3-COLORABILITY | NP-c | 2-colouring | class partitions |
| Networks | TSP | strongly NP-c | convex position | costed routes |
| Networks | MAX CUT | NP-c | min cut; planar | two-sided splits |
| Sets | 3DM, X3C | NP-c | matching | exact assignment, numbers |
| Sets | SET COVER, HITTING SET | NP-c | edge cover; intervals | selection problems |
| Numbers | PARTITION, SUBSET SUM, KNAPSACK | NP-c, weak | small numbers | two-way numeric splits |
| Numbers | 3-PARTITION | strongly NP-c | m fixed | packing, scheduling |
| Storage | BIN PACKING | strongly NP-c | sizes > C/3 | many containers |
| Scheduling | P‖Cmax; 1 with r, d | strongly NP-c | preemption | scheduling variants |
| Programming | 0-1 IP | strongly NP-c | TU matrices | arbitrary constraints |
| Automata | NFA universality, DFA ∩ | PSPACE-c | DFA; fixed k | language questions |

## A17 Practice problems

**Problem 1.** Status of: (a) 2-colorability; (b) Euler circuit; (c) MAX 2SAT; (d) two-machine flow shop; (e) three-machine flow shop; (f) HITTING SET with 2-sets; (g) SET COVER with 2-sets.

**Solution.** (a) P. (b) P. (c) NP-complete. (d) P (Johnson). (e) Strongly NP-complete. (f) NP-complete: it is VERTEX COVER. (g) P: if some element lies in no set, no; otherwise a maximum matching M plus one set per uncovered element gives |U| − |M| sets, the minimum edge cover.

**Problem 2.** SUBSET SUM with 50 numbers, each ≤ 100. (a) Bound the DP table. (b) Why is SUBSET SUM not thereby in P? (c) Could BIN PACKING have such a DP?

**Solution.** (a) S ≤ 5000, so (50 + 1)(5000 + 1) = 255,051 cells. (b) O(nS) is polynomial in magnitudes, not bit lengths: 60-bit numbers make S ≈ 50·2⁶⁰ for an input of about 3000 bits. (c) Not unless P = NP: BIN PACKING is strongly NP-complete, and on polynomially bounded numbers a pseudo-polynomial algorithm is polynomial.

**Problem 3.** Inspectors at bus stops. A: each line is a pair of stops; every line needs an inspected stop. B: stops lie on one road and each line is an interval of positions. Classify both; solve B for [1, 3], [2, 5], [4, 6], [7, 8], [6, 7].

**Solution.** A is HITTING SET with 2-sets = VERTEX COVER: NP-complete. B: greedy by right endpoint. Sorted: [1,3], [2,5], [4,6], [6,7], [7,8]. Pick 3 (hits the first two), 6 (hits [4,6], [6,7]), 8. Three points, optimal because [1,3], [4,6], [7,8] are disjoint. (Greedy checked on 300 random instances.)

**Problem 4.** Assuming SUBSET SUM (a₁…aₙ, t: a subset summing to t?) is NP-complete, prove PARTITION NP-complete.

**Solution.** Membership: one side is the certificate. Let S = ∑aᵢ; if t > S output the no instance (1). Else output a₁…aₙ, b₁ = 2S − t, b₂ = S + t; total 4S, so sides of 2S. Forward: A′ summing to t plus b₁ makes 2S; the rest plus b₂ makes (S − t) + (S + t) = 2S. Backward: b₁ + b₂ = 3S > 2S puts them on opposite sides, and the aᵢ beside b₁ sum to t. Numbers have O(log S) bits. (Checked on 400 random instances, including t = 0 and t > S.)

**Problem 5.** Classify: (a) unit jobs, forest precedence, 10 machines; (b) unit jobs, arbitrary precedence, m in the input; (c) the same with m = 3; (d) arbitrary lengths, 2 machines, preemption; (e) the same without preemption.

**Solution.** (a) P (Hu). (b) NP-complete. (c) Open, then and now. (d) P: max(max pⱼ, S/2) by wrap-around. (e) NP-complete (contains PARTITION), pseudo-polynomial, not strongly.

**Problem 6.** (a) DFAs with 4, 5, 6 states: product size, and consequence for fixed k? (b) Why does this fail with k in the input? (c) Universality for an NFA vs a DFA?

**Solution.** (a) 4·5·6 = 120 states; non-emptiness is reachability, polynomial for fixed k. (b) k automata of n states give nᵏ product states; the problem is PSPACE-complete (A10.1 already gives NP-hardness). (c) NFA: PSPACE-complete. DFA: swap accepting states and test emptiness, linear time.

**Problem 7.** LONG ROUTE: G, s, t, K; a simple s–t path with ≥ K edges? Prove NP-completeness from Hamiltonian s–t path and give an easy case.

**Solution.** The path is a certificate. Map (G, s, t) to (G, s, t, n − 1): a simple path has ≤ n − 1 edges, with equality iff it visits every vertex. Easy case: DAGs, longest(v) = max over arcs uv of longest(u) + 1 in topological order. (Checked on 200 random graphs.)

**Problem 8.** 1979 and current status of linear programming, chromatic index, composite number, graph isomorphism.

**Solution.** LP: open (NP ∩ co-NP) → P. Chromatic index: open → NP-complete (even 3-edge-colouring cubic graphs). Composite number: NP ∩ co-NP → P (2002). Graph isomorphism: open → still open, quasipolynomial.
