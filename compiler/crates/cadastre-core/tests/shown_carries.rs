//! `carries: [data]` in a view: the edges show only those data in their `carries`.

use cadastre_core::{SourceFile, build, compile};

const REGISTRY: &str = r#"
data stock { data levels }
data orders
app shop { -> erp : https/443 [flow] { carries: [stock.levels, orders] } }
app erp { -> bank : https/443 [flow] { carries: [orders] } }
app bank
"#;

fn compiled(attribute: &str) -> cadastre_core::Compilation {
    let views = format!(
        "view v {{\n  title: \"v\"\n  {attribute}\n  select app\n  edges [flow]\n  render text {{ edge_labels: [carries] }}\n}}\n"
    );
    compile(&[
        SourceFile { path: "a.ca".into(), text: REGISTRY.into() },
        SourceFile { path: "v.cav".into(), text: views },
    ])
}

fn text(attribute: &str) -> String {
    build(&compiled(attribute), None).0.into_iter().find(|o| o.format == "text").unwrap().content
}

#[test]
fn the_edges_show_the_data_listed_and_what_they_contain() {
    let all = text("");
    assert!(all.contains("shop -> erp  [levels, orders]"), "{all}");
    let stock = text("carries: [stock]");
    // `stock` keeps `stock.levels`, which it contains; `orders` is left out, and the edge
    // carrying nothing else stays, without a label.
    assert!(stock.contains("shop -> erp  [levels]"), "{stock}");
    assert!(!stock.contains("orders"), "{stock}");
    assert!(stock.lines().any(|l| l.trim_end() == "  erp -> bank"), "{stock}");
}

#[test]
fn data_only() {
    let c = compiled("carries: [stok, shop]");
    let messages: Vec<String> = c.diagnostics.iter().map(|d| d.message.clone()).collect();
    assert!(messages.iter().any(|m| m == "dangling reference: stok"), "{messages:?}");
    assert!(messages.iter().any(|m| m == "shop is a app, data expected"), "{messages:?}");
}
