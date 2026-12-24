//! StandaloneLinePlainConstructorParamFixer runs before MethodArgumentSpaceFixer, as in ECS.

use ecs_rust::ecs_config::read;
use ecs_rust::stream::Stream;

#[test]
fn parameter_attributes_go_on_their_own_line() {
    let json = r#"{"rules": [
        {"class": "PhpCsFixer\\Fixer\\FunctionNotation\\MethodArgumentSpaceFixer", "config": {}},
        {"class": "Symplify\\CodingStandard\\Fixer\\Spacing\\StandaloneLinePlainConstructorParamFixer", "config": {}}
    ]}"#;
    let fixers = read(json).unwrap().fixers;
    let mut s = Stream::from_source(
        b"<?php\nclass A\n{\n    public function __construct(#[\\SensitiveParameter] string $a, $b, $c, $d)\n    {\n    }\n}\n",
    );
    for fixer in &fixers {
        let _ = fixer.is_candidate(&s) && fixer.fix(&mut s);
    }
    assert_eq!(
        String::from_utf8(s.render()).unwrap(),
        "<?php\nclass A\n{\n    public function __construct(\n        #[\\SensitiveParameter]\n        string $a,\n        $b,\n        $c,\n        $d\n    )\n    {\n    }\n}\n"
    );
}
