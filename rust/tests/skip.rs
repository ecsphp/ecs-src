//! ECS skip paths, as blink's finder tests pin them to ECS's FileInfoMatcher
//! and Symfony Finder.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

use ecs_rust::skip::{find, fnmatch, skipped};

/// Tests that change the working directory run one at a time.
static CWD: Mutex<()> = Mutex::new(());

/// A new empty directory, without symlinks in its path.
fn temp_dir() -> PathBuf {
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let n = NEXT.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!("ecs-rust-skip-{}-{n}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    fs::canonicalize(dir).unwrap()
}

fn write(root: &Path, files: &[&str], body: &str) {
    for rel in files {
        let full = root.join(rel);
        fs::create_dir_all(full.parent().unwrap()).unwrap();
        fs::write(full, body).unwrap();
    }
}

fn php() -> Vec<String> {
    vec!["php".to_string()]
}

/// A small project.
fn skip_tree() -> String {
    let root = temp_dir();
    write(
        &root,
        &[
            "old/a.php",
            "old/sub/b.php",
            "old/sub/deep/c.php",
            "old2/d.php",
            "src/Web/Handler/H.php",
            "src/Web/HandlerTest/T.php",
            "src/Foo.php",
            "src/BarFoo.php",
            "src/Zoo.php",
        ],
        "<?php\n",
    );
    std::os::unix::fs::symlink(root.join("old"), root.join("link")).unwrap();
    std::os::unix::fs::symlink(root.join("old/sub"), root.join("deeplink")).unwrap();
    root.to_string_lossy().into_owned()
}

/// Rows marked "quirk" are ECS behaviour that looks surprising but is what the
/// PHP engine does.
#[test]
fn skipped_matches_ecs() {
    let _cwd = CWD.lock().unwrap();
    let root = skip_tree();
    std::env::set_current_dir(&root).unwrap();
    let abs = |rel: &str| format!("{root}/{rel}");
    let cases: Vec<(&str, String, String, bool)> = vec![
        // a file given by its absolute path
        (
            "abs file itself",
            abs("src/Foo.php"),
            abs("src/Foo.php"),
            true,
        ),
        (
            "abs file other",
            abs("src/Foo.php"),
            abs("src/BarFoo.php"),
            false,
        ),
        // "*" crosses "/" in fnmatch
        ("glob same dir", abs("old/*.php"), abs("old/a.php"), true),
        ("glob subdir", abs("old/*.php"), abs("old/sub/b.php"), true),
        (
            "glob deep subdir",
            abs("old/*.php"),
            abs("old/sub/deep/c.php"),
            true,
        ),
        (
            "glob sibling dir",
            abs("old/*.php"),
            abs("old2/d.php"),
            false,
        ),
        (
            "glob unrelated",
            abs("old/*.php"),
            abs("src/Foo.php"),
            false,
        ),
        // "**" is two "*": it needs the "/" that follows it in the pattern
        (
            "double star subdir",
            abs("old/**/*.php"),
            abs("old/sub/b.php"),
            true,
        ),
        (
            "double star top level",
            abs("old/**/*.php"),
            abs("old/a.php"),
            false,
        ),
        // a directory skips everything below it
        ("abs dir child", abs("old"), abs("old/a.php"), true),
        (
            "abs dir deep child",
            abs("old"),
            abs("old/sub/deep/c.php"),
            true,
        ),
        ("abs dir unrelated", abs("old"), abs("src/Foo.php"), false),
        // quirk: plain string prefix, so a directory also skips a sibling it prefixes
        (
            "abs dir prefix sibling (quirk)",
            abs("old"),
            abs("old2/d.php"),
            true,
        ),
        (
            "abs dir prefix sibling dir (quirk)",
            abs("src/Web/Handler"),
            abs("src/Web/HandlerTest/T.php"),
            true,
        ),
        (
            "abs dir no prefix",
            abs("src/Web/Handler"),
            abs("src/Foo.php"),
            false,
        ),
        // trailing slash: the prefix then stops at the directory
        (
            "trailing slash child",
            abs("old") + "/",
            abs("old/sub/b.php"),
            true,
        ),
        (
            "trailing slash sibling",
            abs("old") + "/",
            abs("old2/d.php"),
            false,
        ),
        // relative patterns: "*/" fnmatch, suffix, or realpath against cwd
        (
            "relative dir via realpath",
            "old".into(),
            abs("old/sub/b.php"),
            true,
        ),
        (
            "relative dir sibling",
            "old".into(),
            abs("old2/d.php"),
            false,
        ),
        (
            "relative glob",
            "old/*.php".into(),
            abs("old/sub/deep/c.php"),
            true,
        ),
        (
            "relative glob sibling",
            "old/*.php".into(),
            abs("old2/d.php"),
            false,
        ),
        (
            "relative file suffix",
            "src/Foo.php".into(),
            abs("src/Foo.php"),
            true,
        ),
        (
            "relative file other",
            "src/Foo.php".into(),
            abs("src/Zoo.php"),
            false,
        ),
        // quirk: plain string suffix, so a bare name also skips a longer one
        (
            "bare name suffix (quirk)",
            "Foo.php".into(),
            abs("src/BarFoo.php"),
            true,
        ),
        (
            "relative dir missing",
            "nope".into(),
            abs("old/a.php"),
            false,
        ),
        // a file given relative to cwd: a glob is also matched against its realpath
        (
            "abs glob relative path",
            abs("old/*.php"),
            "old/sub/b.php".into(),
            true,
        ),
        (
            "abs glob relative path sibling",
            abs("old/*.php"),
            "old2/d.php".into(),
            false,
        ),
        (
            "leading star relative path",
            "*/old/*".into(),
            "old/a.php".into(),
            true,
        ),
        // a leading or trailing "*" wraps the pattern in "*…*"
        (
            "leading star segment",
            "*/sub/*".into(),
            abs("old/sub/b.php"),
            true,
        ),
        (
            "leading star no segment",
            "*/sub/*".into(),
            abs("old/a.php"),
            false,
        ),
        (
            "trailing star prefix",
            abs("old") + "*",
            abs("old2/d.php"),
            true,
        ),
        (
            "trailing star relative",
            "src/Web*".into(),
            abs("src/Web/Handler/H.php"),
            true,
        ),
        (
            "trailing star relative miss",
            "src/Web*".into(),
            abs("src/Foo.php"),
            false,
        ),
        // fnmatch's "?" and bracket expressions
        (
            "question mark",
            abs("src/?oo.php"),
            abs("src/Zoo.php"),
            true,
        ),
        (
            "question mark miss",
            abs("src/?oo.php"),
            abs("src/BarFoo.php"),
            false,
        ),
        ("bracket", abs("src/[FZ]oo.php"), abs("src/Zoo.php"), true),
        (
            "bracket negated",
            abs("src/[!FZ]oo.php"),
            abs("src/Zoo.php"),
            false,
        ),
        (
            "bracket range",
            abs("src/[A-Z]oo.php"),
            abs("src/Foo.php"),
            true,
        ),
        // ".." is resolved with realpath, then matched as a directory
        (
            "dotdot dir child",
            abs("src/../old"),
            abs("old/sub/b.php"),
            true,
        ),
        (
            "dotdot dir unrelated",
            abs("src/../old"),
            abs("src/Foo.php"),
            false,
        ),
        (
            "dotdot missing",
            abs("nope/../../gone"),
            abs("old/a.php"),
            false,
        ),
        // realpath: a symlinked directory, from either side
        ("symlinked pattern", abs("link"), abs("old/sub/b.php"), true),
        ("symlinked file path", abs("old"), abs("link/a.php"), true),
        (
            "symlinked pattern unrelated",
            abs("link"),
            abs("src/Foo.php"),
            false,
        ),
        // realpath resolves ".." after the symlink before it, as PHP does, not
        // textually; and a missing directory before ".." makes it fail
        (
            "dotdot after symlink in pattern",
            abs("deeplink/../a.php"),
            abs("old/a.php"),
            true,
        ),
        (
            "relative dotdot after symlink in pattern",
            "deeplink/../a.php".into(),
            abs("old/a.php"),
            true,
        ),
        (
            "dotdot after symlink not textual",
            "deeplink/../a.php".into(),
            abs("a.php"),
            false,
        ),
        (
            "dotdot after symlink dir pattern",
            abs("deeplink/.."),
            abs("old/sub/b.php"),
            true,
        ),
        (
            "dotdot after symlink in path",
            abs("old"),
            abs("deeplink/../a.php"),
            true,
        ),
        (
            "dotdot after missing dir",
            abs("src/Nope/../Foo.php"),
            abs("src/Foo.php"),
            false,
        ),
        // realpath: a pattern that resolves to a file matches only that file
        (
            "realpath file",
            abs("src/./Foo.php"),
            abs("src/Foo.php"),
            true,
        ),
        (
            "realpath file other",
            abs("src/./Foo.php"),
            abs("src/Zoo.php"),
            false,
        ),
        ("empty pattern", String::new(), abs("src/Foo.php"), false),
    ];
    let failed: Vec<_> = cases
        .iter()
        .filter(|(_, pattern, path, want)| {
            skipped(Path::new(path), std::slice::from_ref(pattern)) != *want
        })
        .map(|(name, _, _, _)| *name)
        .collect();
    std::env::set_current_dir(std::env::temp_dir()).unwrap();
    let _ = fs::remove_dir_all(&root);
    assert!(failed.is_empty(), "wrong: {failed:?}");
}

#[test]
fn find_skips_directories_and_globs() {
    let root = skip_tree();
    let cases: [(Vec<String>, Vec<&str>); 2] = [
        (
            vec![format!("{root}/old/*.php")],
            vec![
                "old2/d.php",
                "src/BarFoo.php",
                "src/Foo.php",
                "src/Web/Handler/H.php",
                "src/Web/HandlerTest/T.php",
                "src/Zoo.php",
            ],
        ),
        (
            vec![format!("{root}/src/")],
            vec![
                "old/a.php",
                "old/sub/b.php",
                "old/sub/deep/c.php",
                "old2/d.php",
            ],
        ),
    ];
    for (skip, want) in cases {
        let (found, _) = find(std::slice::from_ref(&root), &skip, &php()).unwrap();
        let got: Vec<_> = found
            .iter()
            .map(|f| f.strip_prefix(&format!("{root}/")).unwrap())
            .collect();
        assert_eq!(got, want, "skip {skip:?}");
    }
    let _ = fs::remove_dir_all(&root);
}

/// Values taken from PHP's fnmatch(): "*" and "?" cross "/", and bracket
/// expressions follow glibc.
#[test]
fn fnmatch_is_php_fnmatch() {
    let cases = [
        ("*", "a/b/.c", true),
        ("a*b", "a/x/b", true),
        ("a?c", "a/c", true),
        ("[]]x", "]x", true),
        ("[!]]x", "]x", false),
        ("[!]]x", "ax", true),
        ("[^a]x", "ax", false),
        ("[a-]x", "-x", true),
        ("[[:digit:]]x", "7x", true),
        ("[[:alpha:]]x", "7x", false),
        ("a[bc", "a[bc", true),
        ("a[bc", "ab", false),
        ("*.php", "x.php.bak", false),
        ("*.php*", "x.php.bak", true),
        ("a**b", "ab", true),
        ("", "", true),
        ("", "a", false),
    ];
    for (pattern, name, want) in cases {
        assert_eq!(
            fnmatch(pattern, name),
            want,
            "fnmatch({pattern:?}, {name:?})"
        );
    }
}

#[test]
fn find_skips_dependency_dirs() {
    let root = temp_dir();
    write(
        &root,
        &[
            "src/a.php",
            "src/sub/b.php",
            "vendor/c.php",
            "vendor/pkg/d.php",
            "node_modules/e.php",
            ".git/f.php",
        ],
        "<?php",
    );
    write(&root, &["src/notphp.txt"], "x");
    let root = root.to_string_lossy().into_owned();
    let (found, discovered) = find(std::slice::from_ref(&root), &[], &php()).unwrap();
    let got: Vec<_> = found
        .iter()
        .map(|f| f.strip_prefix(&format!("{root}/")).unwrap())
        .collect();
    assert_eq!(got, ["src/a.php", "src/sub/b.php"]);
    // dependency dirs and non-.php files are not discovered either
    assert_eq!(discovered, 2);
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn find_counts_skipped_files() {
    let root = temp_dir();
    write(
        &root,
        &["src/a.php", "src/Fixture/b.php", "src/Fixture/c.php"],
        "<?php",
    );
    let root = root.to_string_lossy().into_owned();
    let (found, discovered) = find(
        std::slice::from_ref(&root),
        &["*/Fixture/*".to_string()],
        &php(),
    )
    .unwrap();
    // only a.php is processed, but all three .php files count toward the total
    assert_eq!(found.len(), 1);
    assert_eq!(discovered, 3);
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn skipped_segment_not_substring() {
    let skip = ["*/Fixture/*".to_string(), "*/node_modules/*".to_string()];
    let cases = [
        ("/app/Fixture/X.php", true),
        ("/app/node_modules/pkg/a.php", true),
        ("/app/DataFixtures/ORM/X.php", false),
        ("/app/InstallFixtures/X.php", false),
        ("/app/src/Fixtures.php", false),
    ];
    for (path, want) in cases {
        assert_eq!(skipped(Path::new(path), &skip), want, "{path}");
    }
}

/// Expected values are ECS's SourceFinder and FileInfoMatcher run under PHP on
/// the same tree.
#[test]
fn find_builds_paths_like_symfony_finder() {
    let _cwd = CWD.lock().unwrap();
    let root = temp_dir();
    write(
        &root,
        &[
            "src/Legacy/A.php",
            "src/LegacyOld/B.php",
            "src/C.php",
            "lib/D.php",
        ],
        "<?php echo 1;\n",
    );
    let abs = format!("{}/src", root.to_string_lossy());
    let cases: Vec<(&str, String, &str, Vec<String>)> = vec![
        (
            "",
            "./src".into(),
            "src/Legacy",
            vec!["./src/C.php".into(), "./src/LegacyOld/B.php".into()],
        ),
        (
            "",
            "./src".into(),
            "src/Leg",
            vec![
                "./src/C.php".into(),
                "./src/Legacy/A.php".into(),
                "./src/LegacyOld/B.php".into(),
            ],
        ),
        (
            "",
            "./src".into(),
            "Legacy/A.php",
            vec!["./src/C.php".into(), "./src/LegacyOld/B.php".into()],
        ),
        (
            "",
            "./src".into(),
            "src/Legacy/*",
            vec!["./src/C.php".into(), "./src/LegacyOld/B.php".into()],
        ),
        // the prefix quirk: "src/Legacy" is a string prefix of "src/LegacyOld/B.php"
        ("", "src/".into(), "src/Legacy", vec!["src/C.php".into()]),
        ("", "src/".into(), "src/Leg", vec!["src/C.php".into()]),
        ("", "src".into(), "src/Legacy", vec!["src/C.php".into()]),
        (
            "",
            "src".into(),
            "Legacy/A.php",
            vec!["src/C.php".into(), "src/LegacyOld/B.php".into()],
        ),
        (
            "",
            "src//".into(),
            "src/Legacy/*",
            vec!["src/C.php".into(), "src/LegacyOld/B.php".into()],
        ),
        (
            "",
            abs.clone(),
            "src/Legacy",
            vec![format!("{abs}/C.php"), format!("{abs}/LegacyOld/B.php")],
        ),
        (
            "",
            format!("{abs}/"),
            "src/Leg",
            vec![
                format!("{abs}/C.php"),
                format!("{abs}/Legacy/A.php"),
                format!("{abs}/LegacyOld/B.php"),
            ],
        ),
        (
            "lib",
            "../src".into(),
            "../src/Legacy",
            vec!["../src/C.php".into(), "../src/LegacyOld/B.php".into()],
        ),
        (
            "lib",
            "../src".into(),
            "src/Leg",
            vec![
                "../src/C.php".into(),
                "../src/Legacy/A.php".into(),
                "../src/LegacyOld/B.php".into(),
            ],
        ),
        ("lib", ".".into(), "Legacy/A.php", vec!["./D.php".into()]),
        ("lib", "./".into(), "Legacy/A.php", vec!["./D.php".into()]),
    ];
    for (cwd, source, skip, want) in cases {
        std::env::set_current_dir(root.join(cwd)).unwrap();
        let (found, discovered) =
            find(std::slice::from_ref(&source), &[skip.to_string()], &php()).unwrap();
        assert_eq!(found, want, "cwd {cwd:?}, source {source:?}, skip {skip:?}");
        let want_discovered = if cwd == "lib" && (source == "." || source == "./") {
            1
        } else {
            3
        };
        assert_eq!(
            discovered, want_discovered,
            "cwd {cwd:?}, source {source:?}"
        );
    }
    std::env::set_current_dir(std::env::temp_dir()).unwrap();
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn find_takes_the_configured_extensions_in_a_directory() {
    let root = temp_dir();
    write(&root, &["a.php", "b.phtml", "c.txt", "phtml"], "<?php\n");
    let root = root.to_string_lossy().into_owned();
    let extensions = ["php".to_string(), "phtml".to_string()];
    let (found, discovered) = find(std::slice::from_ref(&root), &[], &extensions).unwrap();
    assert_eq!(found, [format!("{root}/a.php"), format!("{root}/b.phtml")]);
    assert_eq!(discovered, 2);
}

/// As ECS does, so a template can be checked without configuring its extension.
#[test]
fn find_takes_a_file_given_directly_with_any_extension() {
    let root = temp_dir();
    write(&root, &["b.phtml"], "<?php\n");
    let file = root.join("b.phtml").to_string_lossy().into_owned();
    let (found, _) = find(std::slice::from_ref(&file), &[], &php()).unwrap();
    assert_eq!(found, std::slice::from_ref(&file));
    let (found, discovered) = find(
        std::slice::from_ref(&file),
        &["*.phtml".to_string()],
        &php(),
    )
    .unwrap();
    assert!(found.is_empty());
    assert_eq!(discovered, 1);
}
