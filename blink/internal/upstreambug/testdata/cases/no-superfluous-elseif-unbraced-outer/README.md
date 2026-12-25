PHP-CS-Fixer turns the `elseif` of an `if` that is the body of another statement without braces into an `if` on its own line, which moves it out of that statement.

- Upstream: `AbstractNoUselessElseFixer::isSuperfluousElse()` does not look at what the `if` belongs to; no issue is known
- Blink and ecs-rust copy it, to give what PHP ECS gives
