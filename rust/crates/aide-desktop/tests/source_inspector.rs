#[path = "../src/bin/aide-cli/monitor.rs"]
mod monitor;
#[path = "../src/bin/aide-cli/source_inspector.rs"]
mod source_inspector;

use source_inspector::Inspector;
use std::{
    fs,
    path::{Path, PathBuf},
    process, thread,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

struct Root(PathBuf);

impl Root {
    fn new() -> Self {
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path = std::env::temp_dir().join(format!("aide inspector {} {stamp}", process::id()));
        fs::create_dir(&path).unwrap();
        Self(path)
    }

    fn put(&self, name: &str, body: &str) {
        let path = self.0.join(name);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, body).unwrap();
    }
}

impl Drop for Root {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn call(inspector: &mut Inspector, command: &str) -> String {
    let mut bytes = Vec::new();
    inspector.handle(command, &mut bytes).unwrap();
    String::from_utf8(bytes).unwrap()
}

fn snapshot(output: &str) -> &str {
    let id = output
        .strip_prefix("Snapshot: ")
        .expect(output)
        .split_whitespace()
        .next()
        .unwrap();
    assert_eq!(id.len(), 64, "{output}");
    assert!(id.bytes().all(|b| b.is_ascii_hexdigit()), "{output}");
    id
}

#[test]
fn retained_languages_resolve_local_definitions_and_refuse_ambiguity() {
    let root = Root::new();
    root.put("space pkg/helper.py", "def work():\n    return 1\n");
    root.put(
        "space pkg/main.py",
        "from .helper import work as run\nrun()\n",
    );
    root.put("web/helper.ts", "export function work() { return 1; }\n");
    root.put(
        "web/main.tsx",
        "import { work as run } from './helper';\nrun();\nconst view = <div/>;\n",
    );
    root.put("View.xaml", "<Window xmlns:x=\"http://schemas.microsoft.com/winfx/2006/xaml\" x:Class=\"App.View\"><Button Click=\"OnClick\"/></Window>");
    root.put(
        "View.xaml.cs",
        "namespace App; class View { void OnClick() {} }",
    );
    let mut inspector = Inspector::new(&root.0);
    let output = call(&mut inspector, "inspect");
    let py = relationship(&output, "main.py:2-2", "helper.py:1-2");
    relationship(&output, "main.tsx:2-2", "helper.ts:1-1");
    assert!(output.contains("references xaml"), "{output}");
    assert!(
        output
            .lines()
            .any(|l| l.contains("references xaml App.View [") && l.contains("View.xaml.cs:")),
        "{output}"
    );
    assert!(output.contains("App.View.OnClick"), "{output}");
    assert!(call(&mut inspector, &format!("source latest {py}")).contains("return 1"));
    assert_eq!(
        snapshot(&output),
        snapshot(&call(&mut inspector, "graph latest"))
    );
    root.put("web/helper.tsx", "export function work() {}\n");
    root.put("space pkg/helper/__init__.py", "def work():\n    pass\n");
    let ambiguous = call(&mut inspector, "inspect");
    assert!(
        !ambiguous
            .lines()
            .any(|l| l.contains(" calls ") && (l.contains("main.py:") || l.contains("main.tsx:"))),
        "{ambiguous}"
    );
    assert!(ambiguous.contains("unbound"));
}

#[test]
fn retained_references_reject_private_shadowed_and_forged_connections() {
    let root = Root::new();
    root.put(
        "helper.ts",
        "function hidden() {}\nexport function visible() {}\n",
    );
    root.put("main.ts", "import { hidden, visible } from './helper';\nhidden();\nfunction run(visible: any) { visible(); }\n");
    root.put("View.cs", "namespace App; class View { void OnClick() {} }");
    root.put(
        "bad.xaml",
        "<Window xmlns:x=\"urn:wrong\" x:Class=\"App.View\"><Button Click=\"OnClick\"/></Window>",
    );
    let mut inspector = Inspector::new(&root.0);
    let output = call(&mut inspector, "inspect");
    assert!(
        !output
            .lines()
            .any(|l| l.contains(" calls ") || l.contains("references xaml")),
        "{output}"
    );
    root.put("bad.xaml", "<Window><Button></Window>");
    let output = call(&mut inspector, "inspect");
    assert!(output.contains("syntax-error:bad.xaml"), "{output}");
}

#[test]
fn module_imports_keep_local_targets_and_unsupported_gaps_visible() {
    let root = Root::new();
    root.put("helper.py", "def work():\n    return 1\n");
    root.put("main.py", "import helper as h\nh.work()\n");
    root.put("helper.ts", "export function work() {}\n");
    root.put("main.ts", "import * as h from './helper';\nh.work();\n");
    let mut inspector = Inspector::new(&root.0);
    let output = call(&mut inspector, "inspect");
    relationship(&output, "main.py:2-2", "helper.py:1-2");
    relationship(&output, "main.ts:2-2", "helper.ts:1-1");
    assert!(output.contains("python-static-subset"), "{output}");
    assert!(output.contains("typescript-static-subset"), "{output}");
}

#[test]
fn upgrade_parse_error_is_the_literal_nul_not_a_legacy_edit() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../../src/AiDe.Core/Upgrade/UpgradeCoordinator.cs");
    let bytes = fs::read(path).unwrap();
    assert!(bytes.contains(&0));
    let root = Root::new();
    root.put("Original.cs", std::str::from_utf8(&bytes).unwrap());
    let mut inspector = Inspector::new(&root.0);
    assert!(call(&mut inspector, "inspect").contains("syntax-error:Original.cs"));
    let normalized: Vec<u8> = bytes
        .iter()
        .map(|b| if *b == 0 { b' ' } else { *b })
        .collect();
    root.put("Original.cs", std::str::from_utf8(&normalized).unwrap());
    let output = call(&mut inspector, "inspect");
    assert!(!output.contains("syntax-error:Original.cs"), "{output}");
}

#[test]
fn retained_languages_are_reachable_through_the_real_cli() {
    use std::io::Write;
    use std::process::{Command, Stdio};
    let root = Root::new();
    root.put("helper.py", "def work():\n    return 1\n");
    root.put("main.py", "from helper import work\nwork()\n");
    let mut child = Command::new(env!("CARGO_BIN_EXE_aide-cli"))
        .arg("--workbench")
        .current_dir(&root.0)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(
            b"understand inspect\nunderstand graph latest\nunderstand source latest e2\nquit\n",
        )
        .unwrap();
    let result = child.wait_with_output().unwrap();
    assert!(result.status.success(), "{:?}", result);
    let output = String::from_utf8(result.stdout).unwrap();
    relationship(&output, "main.py:2-2", "helper.py:1-2");
    assert!(output.contains("return 1"), "{output}");
}

fn relationship<'a>(output: &'a str, caller: &str, target: &str) -> &'a str {
    let line = output
        .lines()
        .find(|line| {
            line.contains(" calls ")
                && line
                    .split_once(" -> ")
                    .is_some_and(|(left, right)| left.contains(caller) && right.contains(target))
        })
        .expect(output);
    line.split_whitespace().next().unwrap()
}

#[test]
fn rust_scoped_calls_share_identity_and_exact_source_across_edits() {
    let root = Root::new();
    root.put("scope with spaces/src/lib.rs", "mod child;\nmod nested {\n    fn work() {}\n    fn run() { self::work(); super::child::work(); }\n}\nfn run() {\n    crate::child::work();\n}\n");
    root.put(
        "scope with spaces/src/child.rs",
        "// target\npub fn work() {\n    let old_value = 1;\n}\n",
    );
    root.put(
        "other/src/lib.rs",
        "mod child;\nfn run() { child::work(); }\n",
    );
    root.put(
        "other/src/child.rs",
        "pub fn work() { let unwanted = 2; }\n",
    );
    let mut inspector = Inspector::new(&root.0);
    let first = call(&mut inspector, r#"inspect "scope with spaces""#);
    let old = snapshot(&first);
    let edges = call(&mut inspector, "edges latest");
    let graph = call(&mut inspector, "graph latest");
    assert_eq!(snapshot(&edges), old);
    assert_eq!(snapshot(&graph), old);
    assert_eq!(edges, first);
    let id = relationship(
        &edges,
        "scope with spaces/src/lib.rs:7-7",
        "scope with spaces/src/child.rs:2-4",
    );
    assert_eq!(
        relationship(
            &graph,
            "scope with spaces/src/lib.rs:7-7",
            "scope with spaces/src/child.rs:2-4"
        ),
        id
    );
    let narrowed = call(
        &mut inspector,
        r#"graph latest "scope with spaces/src/child.rs""#,
    );
    assert_eq!(snapshot(&narrowed), old);
    assert_eq!(
        relationship(&narrowed, "src/lib.rs:7-7", "src/child.rs:2-4"),
        id
    );
    assert!(!narrowed.contains("src/lib.rs:3-3"), "{narrowed}");
    relationship(&edges, "src/lib.rs:4-4", "src/lib.rs:3-3");
    relationship(&edges, "src/lib.rs:4-4", "src/child.rs:2-4");
    assert!(!edges.contains("other/src"));
    assert!(call(&mut inspector, "edges latest other").contains("Refused"));
    let source = call(&mut inspector, &format!("source latest {id}"));
    assert_eq!(snapshot(&source), old);
    assert!(source.contains("crate::child::work()"), "{source}");
    assert!(
        source.contains("pub fn work() {\n    let old_value = 1;\n}"),
        "{source}"
    );
    assert!(!source.contains("// target"), "{source}");
    root.put(
        "scope with spaces/src/child.rs",
        "// target\npub fn work() {\n    let new_value = 1;\n}\n",
    );
    assert_eq!(call(&mut inspector, &format!("source latest {id}")), source);
    let second = call(&mut inspector, "inspect scope with spaces");
    assert_ne!(snapshot(&second), old);
    assert_eq!(call(&mut inspector, &format!("source {old} {id}")), source);
    assert!(call(&mut inspector, &format!("source latest {id}")).contains("new_value"));
    assert!(call(&mut inspector, "source latest e999").contains("Unavailable"));
    assert!(call(&mut inspector, "graph absent").contains("Unavailable"));
}

#[test]
fn csharp_qualifies_static_methods_and_leaves_unknowns_unbound() {
    let root = Root::new();
    root.put("Alpha.cs", "namespace Alpha;\nstatic class Target {\n    public static void Work() {}\n    public static void Over(int x) {}\n    public static void Over(string x) {}\n}\n");
    root.put("Beta.cs", "namespace Root { namespace Beta {\n    static class Target { public static void Work() {} }\n} }\n");
    root.put("Caller.cs", "using Alpha;\nusing Root.Beta;\nnamespace Main;\nclass Caller {\n    void Run() {\n        Alpha.Target.Work();\n        global::Root.Beta.Target.Work();\n        Target.Work();\n        Alpha.Target.Over(1);\n        void Local() {}\n        Local();\n        { void Inner() {} Inner(); }\n        var External = new object();\n        External.Work();\n        // Alpha.Target.Work();\n        var literal = \"Alpha.Target.Work()\";\n    }\n    void Other() { Local(); }\n}\n");
    let mut inspector = Inspector::new(&root.0);
    let edges = call(&mut inspector, "inspect");
    assert!(edges.contains("Alpha.Target.Work"), "{edges}");
    assert!(edges.contains("Root.Beta.Target.Work"), "{edges}");
    relationship(&edges, "Caller.cs:6-6", "Alpha.cs:3-3");
    relationship(&edges, "Caller.cs:7-7", "Beta.cs:2-2");
    relationship(&edges, "Caller.cs:11-11", "Caller.cs:10-10");
    relationship(&edges, "Caller.cs:12-12", "Caller.cs:12-12");
    assert_eq!(
        edges
            .lines()
            .filter(|line| line.contains(" calls "))
            .count(),
        4,
        "{edges}"
    );
    assert!(edges.contains("unbound"), "{edges}");
}

#[test]
fn omissions_change_identity_and_state_contents_are_excluded() {
    let root = Root::new();
    root.put("src/lib.rs", "fn run() {}\n");
    root.put("notes/store.lock", "");
    root.put("notes/nested/secret.rs", "fn clearly_private() {}");
    root.put("src/toolarge.cs", &"x".repeat(2_000_001));
    let mut inspector = Inspector::new(&root.0);
    let initial = call(&mut inspector, "inspect");
    assert!(initial.contains("state-store:notes"), "{initial}");
    assert!(initial.contains("oversize:src/toolarge.cs"), "{initial}");
    assert!(!initial.contains("secret.rs"), "{initial}");
    for command in [
        "inspect ../",
        "inspect notes",
        "inspect notes/nested",
        "inspect notes/nested/secret.rs",
        "clearly_private notes/nested",
    ] {
        assert!(
            call(&mut inspector, command).contains("Refused"),
            "{command}"
        );
    }
    root.put("notes/nested/secret.rs", "fn changed_private() {}");
    assert_eq!(
        snapshot(&initial),
        snapshot(&call(&mut inspector, "inspect"))
    );
    root.put("src/extra.unsupported", "content");
    let second = call(&mut inspector, "inspect");
    assert!(
        second.contains("unsupported:src/extra.unsupported"),
        "{second}"
    );
    assert_ne!(snapshot(&initial), snapshot(&second));
    root.put("src/extra.unsupported", "another content");
    assert_ne!(
        snapshot(&second),
        snapshot(&call(&mut inspector, "inspect"))
    );
    assert!(call(&mut inspector, "run src").contains("fn run()"));
    assert!(!call(&mut inspector, "changed_private").contains("secret.rs"));
}

#[test]
fn traversal_refuses_links_and_terminal_controls_are_escaped() {
    let root = Root::new();
    root.put(
        "src/lib.rs",
        "fn run() {\n    // \u{1b}[3m\n    self::work();\n}\nfn work() {}\n",
    );
    let outside = Root::new();
    outside.put("private.rs", "fn secret() {}");
    let link = root.0.join("src/escape");
    #[cfg(unix)]
    std::os::unix::fs::symlink(&outside.0, &link).unwrap();
    #[cfg(windows)]
    {
        let status = process::Command::new("cmd.exe")
            .args(["/C", "mklink", "/J"])
            .arg(&link)
            .arg(&outside.0)
            .status()
            .unwrap();
        assert!(status.success());
    }
    let mut inspector = Inspector::new(&root.0);
    let captured = call(&mut inspector, "inspect src");
    assert!(captured.contains("link:src/escape"), "{captured}");
    assert!(!captured.contains("private.rs"), "{captured}");
    assert!(call(&mut inspector, "inspect src/escape/private.rs").contains("Refused"));
    assert!(!call(&mut inspector, "m src").contains('\u{1b}'));
    fs::remove_dir(link)
        .or_else(|_| fs::remove_file(root.0.join("src/escape")))
        .unwrap();
}

#[test]
fn cached_edges_graph_and_source_require_live_public_ancestors() {
    let root = Root::new();
    let body = "fn run() { self::secret(); }\nfn secret() { let retained = 1; }";
    root.put("workspace/pkg/src/lib.rs", body);
    let mut inspector = Inspector::new(&root.0.join("workspace"));
    let captured = call(&mut inspector, "inspect pkg/src/lib.rs");
    let edge = relationship(&captured, "lib.rs:1-", "lib.rs:2-");
    let source = format!("source {} {edge}", snapshot(&captured));
    let check = |inspector: &mut Inspector| {
        for command in ["graph latest pkg/src/lib.rs", "edges latest", &source] {
            let output = call(inspector, command);
            assert!(
                output.starts_with("Refused")
                    && !output.contains("secret")
                    && !output.contains("Snapshot:"),
                "{output}"
            );
        }
    };
    for marker in ["workspace/pkg/store.lock", "store.lock"] {
        root.put(marker, "");
        check(&mut inspector);
        for command in ["inspect pkg/src/lib.rs", "secret pkg/src"] {
            assert!(call(&mut inspector, command).starts_with("Refused"));
        }
        fs::remove_file(root.0.join(marker)).unwrap();
    }
    root.put("workspace/pkg/src/lib.rs", "fn changed() {}");
    assert!(call(&mut inspector, &source).contains("retained"));

    let path = root.0.join("workspace/pkg");
    let moved = root.0.join("moved");
    fs::rename(&path, &moved).unwrap();
    #[cfg(unix)]
    std::os::unix::fs::symlink(&moved, &path).unwrap();
    #[cfg(windows)]
    assert!(
        process::Command::new("cmd.exe")
            .args(["/C", "mklink", "/J"])
            .arg(&path)
            .arg(&moved)
            .status()
            .unwrap()
            .success()
    );
    check(&mut inspector);
    assert!(call(&mut inspector, "inspect pkg/src/lib.rs").starts_with("Refused"));
}

#[test]
fn filtered_graph_checks_the_other_endpoint_too() {
    let root = Root::new();
    root.put("src/lib.rs", "mod child;\nfn run() { child::secret(); }");
    root.put("src/child/mod.rs", "pub fn secret() {}");
    let mut inspector = Inspector::new(&root.0);
    let captured = call(&mut inspector, "inspect src");
    let edge = relationship(&captured, "lib.rs:2-", "mod.rs:1-");
    root.put("src/child/store.lock", "");
    for command in [
        "graph latest src/lib.rs",
        "edges latest",
        &format!("source latest {edge}"),
    ] {
        let output = call(&mut inspector, command);
        assert!(
            output.starts_with("Refused") && !output.contains("secret"),
            "{output}"
        );
    }
}

fn fixture_line(root: &Path, path: &str, marker: &str) -> usize {
    let text = fs::read_to_string(root.join(path)).unwrap();
    let mut lines = text
        .lines()
        .enumerate()
        .filter(|(_, line)| line.contains(marker));
    let (line, _) = lines
        .next()
        .unwrap_or_else(|| panic!("{marker} missing from {path}"));
    assert!(lines.next().is_none(), "{marker} is ambiguous in {path}");
    line + 1
}

#[test]
fn checked_in_projects_expose_known_cross_file_calls() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../..")
        .canonicalize()
        .unwrap();
    let mut inspector = Inspector::new(&root);
    let cs_caller = "src/AiDe.Core/Sessions/TemplateCatalog.cs";
    let cs_target = "src/AiDe.Core/Sessions/TemplateLoader.cs";
    let cs_call = "TemplateLoader.Load(document.Text)";
    let cs_decl = "public static TemplateLoadResult Load(string text)";
    let call_line = fixture_line(&root, cs_caller, cs_call);
    let decl_line = fixture_line(&root, cs_target, cs_decl);
    let started = std::time::Instant::now();
    let capture = call(&mut inspector, "inspect src");
    println!(
        "src capture {:?}: {}",
        started.elapsed(),
        capture.lines().nth(1).unwrap()
    );
    for reason in [
        "parse-time-limit:",
        "syntax-limit:",
        "index-limit:",
        "total-byte-limit:",
        "entry-limit:",
        "file-limit:",
    ] {
        assert!(
            !capture.contains(reason),
            "{reason}: {}",
            capture
                .lines()
                .filter(|l| l.contains(reason))
                .collect::<Vec<_>>()
                .join("\n")
        );
    }
    let csharp = call(&mut inspector, "edges latest src/AiDe.Core/Sessions");
    assert_eq!(snapshot(&capture), snapshot(&csharp));
    assert!(
        csharp.contains("AiDe.Core.Sessions.TemplateLoader.Load"),
        "{csharp}"
    );
    let id = relationship(
        &csharp,
        &format!("{cs_caller}:{call_line}-{call_line}"),
        &format!("{cs_target}:{decl_line}-"),
    );
    let source = call(&mut inspector, &format!("source latest {id}"));
    assert!(
        source.contains(cs_call) && source.contains(cs_decl),
        "{source}"
    );

    let rust_caller = "rust/crates/aide-desktop/src/bin/aide-cli/main.rs";
    let rust_target = "rust/crates/aide-desktop/src/bin/aide-cli/command_line.rs";
    let rust_call = "command_line::parse(rest)";
    let rust_decl = "pub fn parse(text: &str)";
    let call_line = fixture_line(&root, rust_caller, rust_call);
    let decl_line = fixture_line(&root, rust_target, rust_decl);
    let rust = call(
        &mut inspector,
        "inspect rust/crates/aide-desktop/src/bin/aide-cli",
    );
    let id = relationship(
        &rust,
        &format!("{rust_caller}:{call_line}-{call_line}"),
        &format!("{rust_target}:{decl_line}-"),
    );
    let source = call(&mut inspector, &format!("source latest {id}"));
    assert!(
        source.contains(rust_call) && source.contains(rust_decl),
        "{source}"
    );
}

#[test]
fn project_outputs_do_not_consume_the_source_budget() {
    let root = Root::new();
    root.put("src/A/Project.CSPROJ", "<Project />");
    for directory in ["bin", "obj"] {
        for index in 0..17 {
            let path = format!("src/A/{directory}/Debug/dependency{index}.dll");
            root.put(&path, "");
            fs::OpenOptions::new()
                .write(true)
                .open(root.0.join(path))
                .unwrap()
                .set_len(1_999_999)
                .unwrap();
        }
    }
    root.put(
        "src/Z/src/bin/tool.rs",
        "fn run() { self::work(); }\nfn work() {}",
    );
    let mut inspector = Inspector::new(&root.0);
    let captured = call(&mut inspector, "inspect src");
    assert!(
        captured.contains("excluded-directory:src/A/bin"),
        "{captured}"
    );
    assert!(
        captured.contains("excluded-directory:src/A/obj"),
        "{captured}"
    );
    assert!(!captured.contains("dependency"), "{captured}");
    assert!(!captured.contains("total-byte-limit"), "{captured}");
    relationship(
        &captured,
        "src/Z/src/bin/tool.rs:1-",
        "src/Z/src/bin/tool.rs:2-",
    );
    assert!(call(&mut inspector, "work src/Z/src/bin").contains("fn work()"));
}

#[test]
fn filtered_views_keep_capture_totals_and_list_only_local_omissions() {
    let root = Root::new();
    root.put(
        "src/local/lib.rs",
        "fn run() { self::work(); }\nfn work() {}",
    );
    root.put("src/local/local.txt", "");
    root.put("src/other/other.txt", "");
    let mut inspector = Inspector::new(&root.0);
    let captured = call(&mut inspector, "inspect src");
    let id = relationship(&captured, "lib.rs:1-", "lib.rs:2-");
    assert!(captured.contains("unsupported:src/other/other.txt"));

    for verb in ["edges", "graph"] {
        let command = format!("{verb} latest src/local");
        let output = call(&mut inspector, &command);
        assert_eq!(snapshot(&output), snapshot(&captured));
        assert_eq!(relationship(&output, "lib.rs:1-", "lib.rs:2-"), id);
        assert!(output.contains("2 omission(s) in capture"), "{output}");
        assert!(
            output.contains("unsupported:src/local/local.txt"),
            "{output}"
        );
        assert!(!output.contains("other.txt"), "{output}");
        assert!(output.contains("1 omission(s) outside filter"), "{output}");

        // The header still describes retained evidence outside the filter.
        root.put("src/other/store.lock", "");
        assert!(call(&mut inspector, &command).starts_with("Refused"));
        fs::remove_file(root.0.join("src/other/store.lock")).unwrap();
        assert_eq!(call(&mut inspector, &command), output);
    }
}

#[test]
fn refresh_recaptures_latest_scope_without_rewriting_the_old_snapshot() {
    let root = Root::new();
    root.put(
        "src/lib.rs",
        "fn run() { self::work(); }\nfn work() { let before_edit = 1; }",
    );
    root.put("other/lib.rs", "fn outside_scope() {}");
    let mut inspector = Inspector::new(&root.0);
    let first = call(&mut inspector, "inspect src");
    let old = snapshot(&first);
    let edge = relationship(&first, "lib.rs:1-", "lib.rs:2-");
    root.put(
        "src/lib.rs",
        "fn run() { self::work(); }\nfn work() { let after_edit = 1; }",
    );
    let second = call(&mut inspector, "refresh");
    assert_ne!(snapshot(&second), old);
    assert!(
        second.contains("Scope: src") && !second.contains("other"),
        "{second}"
    );
    assert!(call(&mut inspector, &format!("source latest {edge}")).contains("after_edit"));
    assert!(call(&mut inspector, &format!("source {old} {edge}")).contains("before_edit"));
}

#[test]
fn native_notice_stales_affected_captures_and_retains_only_authorized_history() {
    let root = Root::new();
    let source = "fn run() { self::work(); }\nfn work() { let before_edit = 1; }";
    root.put("src/lib.rs", source);
    root.put("other/lib.rs", source);
    let mut monitor = monitor::Monitor::start(&root.0).unwrap();
    assert!(monitor.subscribed());
    let mut inspector = Inspector::new(&root.0);
    let unaffected = call(&mut inspector, "inspect other");
    let first = call(&mut inspector, "inspect src");
    let old = snapshot(&first);
    let edge = relationship(&first, "lib.rs:1-", "lib.rs:2-");
    let historic = format!("source {old} {edge}");

    root.put("src/lib.rs", &source.replace("before_edit", "after_edit"));
    let started = Instant::now();
    loop {
        if let Some(notice) = monitor.poll() {
            assert!(!notice.stale(), "{}", notice.summary());
            inspector.invalidate(&notice);
            if notice.affected(Path::new("src/lib.rs")) {
                println!("Inspector edit receipt after {:?}", started.elapsed());
                break;
            }
        }
        assert!(
            started.elapsed() < Duration::from_secs(5),
            "edit not observed"
        );
        thread::sleep(Duration::from_millis(10));
    }
    for command in [
        "edges latest",
        "graph latest",
        &format!("source latest {edge}"),
    ] {
        let output = call(&mut inspector, command);
        assert!(
            output.starts_with("Stale:") && !output.contains("Snapshot:"),
            "{output}"
        );
    }
    assert_eq!(
        call(&mut inspector, &format!("edges {}", snapshot(&unaffected))),
        unaffected
    );
    let retained = call(&mut inspector, &historic);
    assert!(retained.contains("Stale snapshot") && retained.contains("before_edit"));
    assert!(!retained.contains("after_edit"));

    let refreshed = call(&mut inspector, "refresh");
    assert_ne!(snapshot(&refreshed), old);
    assert!(call(&mut inspector, &format!("source latest {edge}")).contains("after_edit"));
    assert_eq!(retained, call(&mut inspector, &historic));
    inspector.mark_stale();
    assert!(call(&mut inspector, "edges latest").starts_with("Stale:"));
    assert!(
        call(&mut inspector, &format!("edges {}", snapshot(&unaffected)))
            .contains("Stale snapshot")
    );

    root.put("src/store.lock", "");
    for command in [
        historic.as_str(),
        "source latest e1",
        "edges latest",
        "graph latest",
        "refresh",
    ] {
        let output = call(&mut inspector, command);
        assert!(
            output.starts_with("Refused")
                && !output.contains("before_edit")
                && !output.contains("after_edit")
                && !output.contains("Snapshot:"),
            "{output}"
        );
    }
    fs::remove_file(root.0.join("src/store.lock")).unwrap();
    fs::remove_file(root.0.join("src/lib.rs")).unwrap();
    assert!(call(&mut inspector, &historic).starts_with("Refused"));
    let empty = call(&mut inspector, "refresh");
    assert!(empty.contains("0 parsed / 0 captured files"), "{empty}");
    assert_ne!(snapshot(&empty), old);
}

#[test]
fn generated_and_git_paths_cannot_bypass_the_watch_scope() {
    let root = Root::new();
    let body = "fn run() { self::work(); }\nfn work() { let private_bytes = 1; }";
    root.put("pkg/bin/tool.rs", body);
    root.put("pkg/obj/tool.rs", body);
    root.put(".git", "gitdir: private_bytes");
    let mut inspector = Inspector::new(&root.0);
    let public = call(&mut inspector, "inspect pkg");
    let edge = relationship(&public, "bin/tool.rs:1-", "bin/tool.rs:2-");
    root.put("pkg/Project.csproj", "<Project/>");

    for command in [
        "inspect pkg/bin/tool.rs",
        "inspect pkg/obj/tool.rs",
        "inspect .git",
        &format!("source {} {edge}", snapshot(&public)),
    ] {
        let output = call(&mut inspector, command);
        assert!(
            output.starts_with("Refused") && !output.contains("private_bytes"),
            "{output}"
        );
    }
    assert!(!call(&mut inspector, "private_bytes").contains("gitdir:"));
}
