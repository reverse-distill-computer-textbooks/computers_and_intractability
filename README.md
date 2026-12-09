# Computers and Intractability

Original companion to Michael R. Garey and David S. Johnson’s *Computers and Intractability: A Guide to the Theory of NP-Completeness*, W. H. Freeman, 1979, paperback ISBN 0716710455. The seven chapters and Appendix A topic groups follow the original table of contents. The appendix is a study map with selected original examples, not a replacement for the problem catalog.

- [Start reading](chapters/00.md)
- [Edition record](https://search.worldcat.org/title/4195125)
- [Original contents pages in a research-lab teaching reference](https://perso.limos.fr/~palafour/PAPERS/PDF/Garey-Johnson79.pdf#page=2)

## Read locally

~~~sh
python3 -m http.server 8000 --bind 127.0.0.1
~~~

Open http://127.0.0.1:8000. The reader uses pinned CDN assets for Markdown, sanitization, and highlighting. It provides full-text search, an ordered chapter index, section links and source previews. The originals here are the Markdown files and labs, which you can read without browser libraries.

## Run the examples

Python 3 and Rust 2021; no additional packages:

~~~sh
for lab in clause_clique subset_sum; do
  python3 "examples/$lab.py"
  rustc --edition=2021 "examples/$lab.rs" -o "/tmp/gj-study-$lab"
  "/tmp/gj-study-$lab"
done
~~~

Each clique lab checks 514 formulas against truth tables and decodes any found clique. Each subset-sum lab checks 15,625 small queries against explicit subset enumeration, plus three boundary and item-reuse cases. These tests demonstrate the constructions; they do not establish the general complexity classifications.

The MIT license applies to the original material in this repository, not the reference book.
