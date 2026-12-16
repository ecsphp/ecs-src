use ecs_rust::{fixer::apply, rules::all, stream::Stream};
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let mut s = Stream::from_source(&std::fs::read(&a[1]).unwrap());
    let n: usize = a[2].parse().unwrap();
    let mut rules = all();
    rules.truncate(n);
    rules.retain(|r| !r.name().contains("ClassKeywordRemove"));
    apply(&rules, &mut s);
    std::fs::write(&a[3], s.render()).unwrap();
}
