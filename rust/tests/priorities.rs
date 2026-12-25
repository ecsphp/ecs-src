//! Every rule runs at the priority of its PHP fixer. The PHP values are in
//! blink/ecs-fixer-priorities.txt, written by blink/bin/fixer-priorities.php.

use std::collections::HashMap;

use ecs_rust::rules;

#[test]
fn priorities_match_php() {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../blink/ecs-fixer-priorities.txt"
    );
    let php = std::fs::read_to_string(path).unwrap();
    let rust: HashMap<_, _> = rules::all()
        .iter()
        .map(|f| (f.name(), f.priority()))
        .collect();

    let mut wrong = Vec::new();
    for line in php.lines() {
        let (class, priority) = line.split_once(' ').unwrap();
        let want: i32 = priority.parse().unwrap();
        if let Some(&have) = rust.get(class)
            && have != want
        {
            wrong.push(format!("{class}: priority {have}, PHP has {want}"));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
