use std::collections::VecDeque;
type Mask = u32;
fn has(m: Mask, s: usize) -> bool { m & (1 << s) != 0 }
fn pred(edges: &[Vec<usize>], target: Mask) -> Mask {
    edges.iter().enumerate().fold(0, |bits, (s, es)| {
        bits | ((es.iter().any(|&t| has(target,t)) as Mask) << s)
    })
}
fn eu(edges: &[Vec<usize>], allowed: Mask, target: Mask) -> Mask {
    let mut z = target;
    loop { let next = z | (allowed & pred(edges,z)); if next==z {return z;} z=next; }
}
fn eg(edges: &[Vec<usize>], good: Mask) -> Mask {
    let mut z = good;
    loop { let next = good & pred(edges,z); if next==z {return z;} z=next; }
}
fn search(edges: &[Vec<usize>], start: usize, allowed: Mask, target: Mask) -> Option<Vec<usize>> {
    let mut queue=VecDeque::from([vec![start]]);
    let mut seen=1 << start;
    while let Some(path)=queue.pop_front(){
        let s=*path.last().unwrap();
        if has(target,s) { return Some(path); }
        if has(allowed,s) {
            for &t in &edges[s] {
                if !has(seen,t) {
                    seen |= 1 << t;
                    let mut next=path.clone(); next.push(t); queue.push_back(next);
                }
            }
        }
    }
    None
}
fn accepting_cycle(edges: &[Vec<usize>], start: usize, accepting: Mask) -> bool {
    let all=(1u32 << edges.len())-1;
    (0..edges.len()).any(|a| has(accepting,a) &&
        search(edges,start,all,1 << a).is_some() &&
        edges[a].iter().any(|&t| search(edges,t,all,1 << a).is_some()))
}
fn brute_walk(edges: &[Vec<usize>], start: usize, len: usize, good: Mask) -> bool {
    has(good,start) && (len==0 || edges[start].iter().any(|&t| brute_walk(edges,t,len-1,good)))
}
fn tests() -> usize {
    let rows: Vec<Vec<_>>=(0..8).map(|m|(0..3).filter(|&s|has(m,s)).collect()).collect();
    let mut count=0;
    for a in 1..8 {for b in 1..8 {for c in 1..8 {
        let graph=[rows[a].clone(),rows[b].clone(),rows[c].clone()];
        for good in 0..8 {
            let actual=eg(&graph,good);
            for s in 0..3 { assert_eq!(has(actual,s),brute_walk(&graph,s,3,good)); }
            for target in 0..8 {
                let actual=eu(&graph,good,target);
                for s in 0..3 {assert_eq!(has(actual,s),search(&graph,s,good,target).is_some());}
                count+=1;
            }
        }
    }}}
    assert!(!accepting_cycle(&[vec![1],vec![2],vec![2]],0,2));
    assert!(accepting_cycle(&[vec![1],vec![2],vec![1]],0,2));
    count
}
fn main(){
    let normal=[vec![0,1],vec![0,1],vec![2]];
    let bad=[vec![0,1],vec![0,1,2],vec![2]];
    let trace=search(&bad,0,7,4).unwrap();
    assert_eq!(trace,[0,1,2]);
    assert!(search(&normal,0,7,4).is_none());
    assert!(has(eg(&normal,2),1));
    assert!(has(eu(&normal,2,1),1));
    println!("safety_impossible_on_normal=true");
    println!("unsafe_trace={}",trace.iter().map(usize::to_string).collect::<Vec<_>>().join(","));
    println!("full_can_persist=true full_can_eventually_empty=true");
    println!("accepting_after_prefix_only=false accepting_on_cycle=true");
    println!("exhaustive_eu_cases={}",tests());
}
