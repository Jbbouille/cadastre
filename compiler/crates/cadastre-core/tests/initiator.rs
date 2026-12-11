//! `initiator`: with `arrows: data`, a dot at the end that opens the connection, the
//! arrowhead following the data.

use cadastre_core::{SourceFile, build, compile};

const REGISTRY: &str = r#"
app reader { -> files : sftp [flow] { exchange: pull } }
app files
app sender { -> files : sftp [flow] { exchange: push } }
"#;

fn dot(render: &str) -> String {
    let views = format!("view v {{\n  select app\n  edges [flow]\n  render dot {{ {render} }}\n}}\n");
    let c = compile(&[
        SourceFile { path: "a.ca".into(), text: REGISTRY.into() },
        SourceFile { path: "v.cav".into(), text: views },
    ]);
    build(&c, None).0.into_iter().find(|o| o.format == "dot").unwrap().content
}

#[test]
fn a_dot_at_the_end_that_opens_the_connection() {
    let data = dot("arrows: data  placement: data  legend: true  edge_labels: none");
    let edge = |from: &str, to: &str| {
        data.lines()
            .find(|l| l.contains(&format!("{from} -> ")) && l.contains(to) && l.contains("dir="))
            .unwrap_or_else(|| panic!("{from} -> {to}: {data}"))
            .to_owned()
    };
    // `sender` pushes: drawn from it, its dot at the tail. `reader` pulls: drawn from `files`,
    // the data going to it, its dot against it at the head.
    let (sender, files, reader) = ("n2", "n1", "n0");
    let push = edge(sender, files);
    assert!(push.contains("arrowtail=dot") && push.contains("arrowhead=normal"), "{push}");
    let pull = edge(files, reader);
    assert!(pull.contains("arrowtail=none") && pull.contains("arrowhead=dotnormal"), "{pull}");
    assert!(data.contains("the end that opens the connection"), "{data}");
    // A labeled edge, in two halves through its label: the dot on the half at the initiator.
    let labeled = dot("arrows: data  placement: data");
    assert!(labeled.lines().any(|l| l.starts_with("  n2 -> e") && l.contains("arrowtail=dot")), "{labeled}");
    assert!(labeled.lines().any(|l| l.contains(" -> n0 ") && l.contains("arrowhead=dotnormal")), "{labeled}");
    // The view to move by hand marks the same ends.
    let c = compile(&[
        SourceFile { path: "a.ca".into(), text: REGISTRY.into() },
        SourceFile {
            path: "v.cav".into(),
            text: "view v {
  select app
  edges [flow]
  render svg { arrows: data  placement: data }
}
"
            .into(),
        },
    ]);
    let elements: serde_json::Value = serde_json::from_str(&cadastre_core::cytoscape(&c, "v", None).unwrap()).unwrap();
    let marked: Vec<(bool, bool)> = elements["edges"]
        .as_array()
        .unwrap()
        .iter()
        .map(|e| (e["data"]["tailDot"] == true, e["data"]["headDot"] == true))
        .collect();
    assert_eq!(marked, [(false, true), (true, false)], "{elements}");
    // Off on demand, and in the orientation of the connections, where the arrow says it.
    for render in ["arrows: data  initiator: false", ""] {
        let plain = dot(render);
        assert!(!plain.contains("arrowtail=dot") && !plain.contains("dotnormal"), "{plain}");
    }
}

#[test]
fn placed_along_the_connection_the_arrow_turned_towards_the_reader() {
    // `arrows: data` alone, the layout of the connections (`placement: connection`): the reader, that opens the connection, before `files`, the
    // arrow turned towards it, its dot still against it; the push unchanged.
    let along = dot("arrows: data  edge_labels: none");
    let (sender, files, reader) = ("n2", "n1", "n0");
    let pull = along.lines().find(|l| l.contains(&format!("{reader} -> {files}"))).unwrap_or_else(|| panic!("{along}"));
    assert!(pull.contains("arrowtail=dotnormal") && pull.contains("arrowhead=none"), "{pull}");
    assert!(!along.contains(&format!("{files} -> {reader}")), "{along}");
    let push = along.lines().find(|l| l.contains(&format!("{sender} -> {files}"))).unwrap();
    assert!(push.contains("arrowtail=dot") && push.contains("arrowhead=normal"), "{push}");
    assert_eq!(dot("arrows: data  placement: connection  edge_labels: none"), along);
    // `orientation: data`, replaced, still draws as `arrows: data, placement: data`.
    assert_eq!(dot("orientation: data"), dot("arrows: data  placement: data"));
}

#[test]
fn orientation_is_replaced_by_arrows_and_placement() {
    let c = compile(&[
        SourceFile { path: "a.ca".into(), text: REGISTRY.into() },
        SourceFile {
            path: "v.cav".into(),
            text: "view v {
  title: \"v\"
  select app
  edges [flow]
  render svg { orientation: data }
}
"
            .into(),
        },
    ]);
    let warning = c.diagnostics.iter().find(|d| d.message == "orientation is replaced by arrows and placement");
    let help = format!("{warning:?}");
    assert!(help.contains("arrows: data, placement: data"), "{help}");
}
