# A · A map of hard problem families

*Selective study map to the 1979 catalog: covers its topic groups in order with fresh examples and cautions, not a reproduction of individual catalog entries. Examples clarify formulations, not blanket complexity classifications. Historical open problems should not be assumed still open.*

## A1 Graph structure as a constraint system

Draw vertices for objects and edges for relationships; then identify the exact witness. For example, a triangle is a clique of size three but cannot be colored with two colors. Those are different questions about the same input, not interchangeable hardness statements.

### A1.1 Cover the required objects or divide them into classes

In vertex cover, a chosen endpoint must touch every edge. On a three-leaf star the center alone suffices. In a coloring partition, adjacent vertices must instead go to distinct classes; the same star needs two. Choose the formulation that reflects whether overlap is permitted.

### A1.2 Find a structure inside a graph or add one around it

A triangle within a square with one diagonal witnesses a three-clique. Removing the diagonal eliminates that witness. Specify whether a subgraph must be induced, and whether a supergraph can add vertices as well as edges. Those choices change the question, not just its presentation.

### A1.3 Choose an order instead of a subset

With a graph drawn along a line, bandwidth measures the largest difference between endpoints' positions. A path ordered along itself has bandwidth one. Decisions about layout, compilation, or placement should distinguish a feasible order from the particular objective computed from it.

### A1.4 Specify which relationships a mapping preserves

A graph homomorphism preserves edges but may identify distinct vertices. A four-cycle maps onto a single edge by alternating its endpoints; it is not isomorphic to that edge. Test preservation, injectivity, surjectivity, and inverse preservation individually when comparing related problem formulations.

### A1.5 Name graph variants precisely

A local property can interact unexpectedly with a global bound. For example, a path on three vertices and a triangle each have a dominating set of one vertex, though their coloring requirements differ. Avoid inferring difficulty for a whole graph class from another property.

## A2 Build or operate a network under a budget

Distinguish building links, imposing resilience, and using already built links. A triangle network can lose any one edge and stay connected; any spanning tree of it cannot. The same vertex and edge counts do not communicate which guarantee your network must meet.

### A2.1 Add requirements to a spanning structure

Ordinary minimum spanning tree is polynomial-time solvable. A degree cap of two changes the selected connected acyclic spanning structure into a path, and can force rejection of the cheapest ordinary tree. Do not transfer an algorithm or hardness result until checking the added requirements.

### A2.2 Specify what must be separated

A cut separates vertex groups by removing crossing edges. In a star, removing one leaf edge disconnects the graph, but it does not place the remaining vertices in equally sized groups. An unrestricted cut and a balanced cut have different feasible sets.

### A2.3 Routes may compete or form long tours

Finding one shortest route differs from visiting a collection of sites or choosing multiple routes under shared constraints. A four-cycle offers a simple tour through all four vertices; deleting an edge leaves a spanning path but no closed tour. State whether return is required.

### A2.4 Distinguish flow from indivisible choices

Two unit shipments fit down two parallel links of capacity one each. One indivisible two-unit shipment does not, although a divisible shipment of value two can be split. Specify whether traffic is divisible, whether it has several commodities, and whether those commodities share capacities.

### A2.5 Other choices in network layout

A continuous layout or geometry requirement can change a combinatorial connection problem. Before modeling a link as an abstract edge, record whether wiring cost, crossing restrictions, or required placement matters. A cheap abstract solution may not represent an admissible physical design.

## A3 Reason with families of subsets

Set systems encode tasks, features, and constraints without assuming graph edges. For U={a,b,c} and sets {a,b} and {b,c}, their union covers U but the two sets do not partition it. Write down allowed overlap, universe, and coverage requirements together.

### A3.1 Cover, intersect, or split sets

With {a,b} and {b,c}, picking b hits both sets, whereas choosing the sets themselves covers the universe. A split requires each listed set to contain elements on both sides. These roles are related but not identical; state whether candidate objects are elements or sets.

### A3.2 Account for the weight of choices

A set covering three features at cost 9 can be worse than two sets covering the same features at costs 3 and 4. Add a budget when cost, not count, governs acceptability. For numeric instances, distinguish polynomial behavior in bit length from pseudo-polynomial behavior in the budget.

## A4 Model the layout and use of information

Storage and retrieval constraints often combine a representation with an operation cost. A compact representation is not automatically cheaper to query. Define allowed representations and count the relevant cost explicitly so two plans are compared under the same assumptions.

### A4.1 Place indivisible objects within limits

For bins of capacity 8, objects of sizes 5, 4, and 4 fit into two bins as 5 and 4+4. Total volume alone can fail to determine feasibility: three size-5 items require three bins despite using only 15 total units. Treat indivisibility as a modeling choice.

### A4.2 Specify what the encoding preserves

An encoding must meet a particular space or structural objective and recover what the problem requires. A run-length representation can compress AAAAAB but expand a short alternating string. Establish the allowed representation family and worst-case or workload measure before generalizing from sample compression.

### A4.3 Balance retrieval design against maintenance

A database layout that stores a materialized result may shorten one query at the cost of space and update work. Specify which queries and updates must be supported, along with schema constraints and budgets. A result for one database subproblem does not classify database operations as a whole.

## A5 Choose schedules under explicit resource rules

Scheduling models turn jobs, resources, and temporal constraints into a candidate calendar. A certificate should reveal processor assignment, starting time, and any interruptions. When reading a classification, check whether the rule permits preemption and whether the cost is lateness, finishing time, or something else.

### A5.1 Order tasks on a single machine

Two independent jobs of lengths 2 and 4 both finishing by time 6 do not care which runs first. If the first job is due at time 2, the order matters. This illustrates why scheduling classifications must include due-date and release assumptions.

### A5.2 Distribute work among processors

Jobs of lengths 5, 4, and 3 fit a maximum load of 7 on two identical processors by assigning 5 to one and 4+3 to the other. Processor speeds, transfer overhead, and eligible assignments can change the problem even when the job list is fixed.

### A5.3 Respect successive operations across workstations

A job whose second operation depends on the first cannot occupy both workstations simultaneously. Other jobs may overlap if their reservations use different machines. Check machine conflicts and within-job precedence separately; neither condition implies the other.

### A5.4 Read the variant's exact timing contract

A scheduling result for jobs available at time zero need not apply unchanged if release times or setup durations are added. Even a small change can alter which schedules are admissible. A useful study exercise is to alter one assumption and explicitly identify the new witness checks.

## A6 Add discrete restrictions to optimization

Linear inequalities can describe a relaxed feasible region, while integral or binary decisions select only some points. In 2x≤1 with binary x, only zero is allowed; the continuous relaxation admits 1/2. Use a relaxation for bounds but not as proof an integer solution exists.

## A7 Inspect binary encodings of numbers

Number problems are specified using representations whose lengths may be much smaller than their magnitudes. A loop to N is exponential in the bit length for arbitrary binary N. Track representation and domain when comparing exact arithmetic, divisibility, and equation-solvability results.

### A7.1 Verify a divisor or modular relationship

A proposed divisor d of N can be checked by a remainder computation. That check does not imply finding a useful divisor is easy, and it does not classify every divisibility variant as hard. State the admissible divisor range and whether there are simultaneous conditions.

### A7.2 Test a proposed solution against all equations

For x+y=5 and x−y=1, (3,2) is a valid integer witness. Changing the domain to nonnegative integers excludes negative witnesses; allowing unbounded witnesses can complicate membership arguments. Distinguish solving an arbitrary system from verifying a bounded proposed solution.

### A7.3 Translate symbolic conditions into verifiable ones

A matrix or permutation equation may pose several distinct choices about operands, field, bounds, and allowed transformations. Write those choices out before selecting a reduction. A numerical identity verified over integers can behave differently when interpreted modulo a fixed base.

## A8 Distinguish a solution sequence from a strategy

A one-player puzzle may ask for moves reaching a goal; a two-player game may ask for a strategy that handles every opponent response. A short winning line against one opponent is not a strategy certificate. Encode the board size and rule restrictions before comparing complexities.

## A9 Formalize choices as formulas

Logic problems often represent a question about assignments, logical consequence, or formulas over a specified language. A formula can fail to be valid while still having some satisfying assignment. Keep quantifiers explicit, because existence of one assignment differs from truth under every assignment.

### A9.1 Use assignments as propositional witnesses

The expression (p OR q) AND NOT p is satisfied by p=false, q=true, and falsified by p=q=false. To prove satisfiability, exhibit one assignment; to refute validity, exhibit one counterassignment. Restricting permitted clauses can change the complexity of the associated decision question.

### A9.2 Track logical syntax and the requested inference

A consequence question asks whether every permitted interpretation satisfying the premises also satisfies the conclusion. It is different from asking whether the premises and conclusion can be true together. Include the logical fragment and interpretation model when describing a related reduction or algorithm.

## A10 Use the representation as part of the problem

A regular language can be represented by an automaton or by another formalism. Two descriptions of the same language may be very different sizes. State which representation the input uses and which decision is being made before appealing to a result about the language family.

### A10.1 Do not confuse acceptance with a question about machines

A deterministic automaton can process a fixed word in one transition per symbol with direct lookup. A question involving several automata or changing the machines is not the same task. Identify whether the witness is a word, an accepting computation, or a transformed machine.

### A10.2 Distinguish a string from an entire language

A grammar may derive a given short string while failing to cover all strings over its alphabet. Recognizing a word, finding a word with a property, and comparing descriptions of whole languages require different arguments. Classify the exact grammar and decision rather than the topic label.

## A11 Formalize when a program change counts as better

A compiler optimization has to specify semantic preservation and a performance criterion. An instruction sequence can be shorter but slower on a chosen machine. When studying a decision formulation, require a precise target, an allowed transformation, and a criterion for accepting the output.

### A11.1 Map computations to machine resources

A machine with two registers may need a spill if three live values must coexist. Instruction selection, scheduling, and register allocation impose different constraints. A check for one particular register assignment should verify overlapping live ranges; finding the best assignment is a separate task.

### A11.2 Separate abstract program schemes from executions

Program schemes isolate structural issues such as data dependencies or allowable rearrangements. A reordering of independent operations may be harmless, while swapping updates connected by a dependency changes behavior. Study the restricted model before transferring conclusions to a real language with aliasing or side effects.

## A12 Use the same checklist outside familiar categories

An unusual application still needs a formal input, a yes condition, and a clearly bounded witness if claiming membership in NP. Choose a toy instance and verify both a yes and a no case. Do not infer hardness merely because the application appears in a broad catalog group.

## A13 Treat open status as historical metadata

A problem described as open in 1979 is not necessarily open now. Use the original wording only to identify the variant, then consult later primary literature and compare assumptions. Missing evidence for a solution is not proof that the original question remains unresolved.

