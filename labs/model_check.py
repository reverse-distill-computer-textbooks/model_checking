"""Dependency-free checks for a total finite teaching graph."""
from itertools import product


def pred(edges, target):
    return {s for s, es in enumerate(edges) if target.intersection(es)}


def eu(edges, allowed, target):
    out = set(target)
    while (nxt := out | (allowed & pred(edges, out))) != out:
        out = nxt
    return out


def eg(edges, good):
    out = set(good)
    while (nxt := good & pred(edges, out)) != out:
        out = nxt
    return out


def search(edges, start, allowed, target):
    """Shortest path with allowed prefix; terminal may be outside allowed."""
    todo = [(start,)]
    seen = {start}
    for trace in todo:
        s = trace[-1]
        if s in target:
            return trace
        if s in allowed:
            for t in edges[s]:
                if t not in seen:
                    seen.add(t)
                    todo.append(trace + (t,))
    return None


def accepting_cycle(edges, start, accepting):
    all_states = set(range(len(edges)))
    return any(search(edges, start, all_states, {a}) is not None and
               any(search(edges, t, all_states, {a}) is not None for t in edges[a])
               for a in accepting)


def brute_walk(edges, s, length, good):
    if s not in good:
        return False
    return length == 0 or any(brute_walk(edges, t, length - 1, good) for t in edges[s])


def tests():
    n = 3
    masks = [{s for s in range(n) if m >> s & 1} for m in range(1 << n)]
    cases = 0
    for rows in product(masks[1:], repeat=n):
        graph = [sorted(r) for r in rows]
        for good in masks:
            assert eg(graph, good) == {s for s in range(n) if brute_walk(graph, s, n, good)}
            for target in masks:
                assert eu(graph, good, target) == {s for s in range(n) if search(graph, s, good, target) is not None}
                cases += 1
    assert not accepting_cycle([[1],[2],[2]],0,{1})
    assert accepting_cycle([[1],[2],[1]],0,{1})
    return cases


if __name__ == "__main__":
    # One-word buffer: empty, full, sticky bad; bad DUT adds double-accept edge.
    normal = [[0,1], [0,1], [2]]
    bad = [[0,1], [0,1,2], [2]]
    reachable_bad = search(bad,0,{0,1,2},{2})
    assert reachable_bad == (0,1,2)
    assert search(normal,0,{0,1,2},{2}) is None
    assert 1 in eg(normal,{1})
    assert 1 in eu(normal,{1},{0})
    print("safety_impossible_on_normal=true")
    print("unsafe_trace=" + ",".join(map(str,reachable_bad)))
    print("full_can_persist=true full_can_eventually_empty=true")
    print("accepting_after_prefix_only=false accepting_on_cycle=true")
    print(f"exhaustive_eu_cases={tests()}")
