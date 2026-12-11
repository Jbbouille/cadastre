//! `carries_only: [data]` in `render`: the edges show only those data among those they carry.

use cadastre_core::{Compilation, Severity, SourceFile, build, compile};

/// A data in parts: a kind of the project made from `data`, nested in a data.
const REGISTRY: &str = r#"
kind dataset { like: data, parents: data }
data stock { dataset levels }
data orders
app shop { -> erp : https/443 [flow] { carries: [levels, orders] } }
app erp { -> bank : https/443 [flow] { carries: [orders] } }
app bank
system sales {
  process ordering {
    step shop -> erp
    step erp -> bank
  }
}
"#;

fn compiled(view: &str) -> Compilation {
    compile(&[
        SourceFile { path: "a.ca".into(), text: REGISTRY.into() },
        SourceFile { path: "v.cav".into(), text: format!("view v {{\n  title: \"v\"\n{view}\n}}\n") },
    ])
}

fn errors(c: &Compilation) -> Vec<String> {
    c.diagnostics.iter().filter(|d| d.severity == Severity::Error).map(|d| d.message.clone()).collect()
}

fn output(view: &str, format: &str) -> String {
    let c = compiled(view);
    assert!(errors(&c).is_empty(), "{:?}", errors(&c));
    build(&c, None).0.into_iter().find(|o| o.format == format).unwrap().content
}

fn text(options: &str) -> String {
    output(&format!("  select app\n  edges [flow]\n  render text {{ edge_labels: [carries]{options} }}"), "text")
}

#[test]
fn the_edges_show_the_data_listed_and_what_they_contain() {
    let all = text("");
    assert!(all.contains("shop -> erp  [levels, orders]"), "{all}");
    // `stock` keeps `levels`, which it contains; `orders` is left out, and the edge carrying
    // nothing else stays, without a label.
    let stock = text(", carries_only: [stock]");
    assert!(stock.contains("shop -> erp  [levels]"), "{stock}");
    assert!(!stock.contains("orders"), "{stock}");
    assert!(stock.lines().any(|l| l.trim_end() == "  erp -> bank"), "{stock}");
    // A part of a data is listed as a data is.
    assert_eq!(text(", carries_only: [levels]"), stock);
    // An edge is not selected by it: `where carries has` does that.
    assert!(stock.contains("erp -> bank") && text(", carries_only: [orders]").contains("shop -> erp  [orders]"));
}

#[test]
fn the_messages_of_a_sequence_show_them_too() {
    let sequence = |options: &str| {
        output(&format!("  select app\n  edges process(ordering)\n  render sequence {{ {options} }}"), "sequence")
    };
    let all = sequence("");
    assert!(all.contains("levels, orders"), "{all}");
    let stock = sequence("carries_only: [stock]");
    assert!(stock.contains("levels") && !stock.contains("orders"), "{stock}");
}

#[test]
fn names_of_data_only() {
    let messages = |view: &str| errors(&compiled(view));
    let wrong = messages("  select app\n  edges [flow]\n  render text { carries_only: [stok, shop, \"stock\"] }");
    assert!(wrong.iter().any(|m| m == "dangling reference: stok"), "{wrong:?}");
    assert!(wrong.iter().any(|m| m == "shop is a app, data expected"), "{wrong:?}");
    assert!(wrong.iter().any(|m| m == "carries_only lists names of data, not \"stock\""), "{wrong:?}");
    let empty = messages("  select app\n  edges [flow]\n  render text { carries_only: [] }");
    assert_eq!(empty, ["carries_only lists the data the edges show"]);
    // An option of `render`, not an attribute of the view.
    let attribute = messages("  carries: [stock]\n  select app\n  edges [flow]");
    assert_eq!(attribute, ["unknown view attribute: carries"]);
}
