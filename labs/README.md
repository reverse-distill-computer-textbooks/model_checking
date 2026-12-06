# Verification labs

These are original teaching examples for finite hardware graphs, not a full CTL, LTL, or industrial HDL checker. Each graph is total, edges consume one abstract step, and a loop need not imply any physical clock rate.

```sh
python3 labs/model_check.py > /tmp/clarke-python.txt
rustc --edition=2021 labs/model_check.rs -o /tmp/clarke-lab
/tmp/clarke-lab > /tmp/clarke-rust.txt
diff -u /tmp/clarke-python.txt /tmp/clarke-rust.txt
```

Each version checks 343 labeled-edge structures (every total directed graph on three indexed states), all eight prefix sets and eight target sets (21,952 EU cases), plus EG across all eight constraint sets per graph. EU is cross-checked with an explicit shortest path whose non-final states must satisfy its prefix condition. EG is cross-checked by exhaustively enumerating `n` consecutive edges within the candidate invariant: the `n+1` visited positions in an n-state graph guarantee repetition. This bound is for the finite graph question, not a claim about bounded liveness verification generally. A separate accepting-cycle check requires a reachable accepting node with a nonempty return walk, not a single visit. Both versions test a normal one-word teaching buffer and a controlled faulty variant. A three-state exhaustive check exercises the algorithms but is not formal verification of the lab implementation.

## Edition and sources

- Edmund M. Clarke Jr., Orna Grumberg, and Doron A. Peled, *Model Checking*, first edition, MIT Press, ISBN 9780262032704. The [publisher's record](https://mitpress.mit.edu/9780262032704/model-checking/) records December 20, 1999; the same ISBN has a January 2000 date in the [course bookseller record with full contents](https://ursinus.ecampus.com/model-checking-edmund-m-clarke-orna/bk/9780262032704). These are records of the same edition, not a second edition.
- The [author's publications list](https://www.cs.cmu.edu/~emc/publications.html) confirms first-edition attribution and year. The MIT Press first-edition webpage displays an incorrect surname; the first-edition catalog and author records show Peled.
- The [expanded second edition](https://mitpress.mit.edu/9780262038836/model-checking/) reorganizes the book and adds material; its chapter numbers are not used here.
