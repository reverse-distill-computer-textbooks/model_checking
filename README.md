# Model Checking: Study Notes

Original study companion to Edmund M. Clarke Jr., Orna Grumberg, and Doron A. Peled, [First edition (MIT Press, 1999)](https://www.cs.cmu.edu/~emc/publications.html). Tracks the first edition (ISBN 9780262032704), also listed as 2000 in some bibliographies. The [publisher ISBN and release record](https://mitpress.mit.edu/9780262032704/model-checking/) lists December 1999 but misspells a coauthor’s name; Clarke’s publication record confirms Peled. The examples demonstrate finite models under stated assumptions and do not establish implementation signoff.

- [Run the Python and Rust labs](labs/README.md).
- For the searchable reader, run `python3 -m http.server 8000` from this directory and open [localhost:8000](http://localhost:8000/).
- To navigate in GitHub, use the same chapter index below.

Each chapter identifies the assumptions behind its main techniques and gives an original check or exercise. Use the two languages to compare observable results, not to infer correctness simply from agreement.

## Chapters

- [1. Why model checking?](chapters/ch-01.md)
- [2. Modeling systems](chapters/ch-02.md)
- [3. Temporal logics](chapters/ch-03.md)
- [4. Computing temporal verdicts](chapters/ch-04.md)
- [5. Binary decision diagrams](chapters/ch-05.md)
- [6. Symbolic model checking](chapters/ch-06.md)
- [7. The modal μ-calculus](chapters/ch-07.md)
- [8. Working with a model checker](chapters/ch-08.md)
- [9. Automata and model checking](chapters/ch-09.md)
- [10. Partial-order reduction](chapters/ch-10.md)
- [11. Relations between structures](chapters/ch-11.md)
- [12. Compositional reasoning](chapters/ch-12.md)
- [13. Abstraction](chapters/ch-13.md)
- [14. Symmetry reduction](chapters/ch-14.md)
- [15. Families of finite machines](chapters/ch-15.md)
- [16. Discrete time and quantitative analysis](chapters/ch-16.md)
- [17. Continuous time](chapters/ch-17.md)
- [18. Conclusion](chapters/ch-18.md)

The notes and toy examples are original. The [MIT license](LICENSE) applies only to this repository's original materials.
