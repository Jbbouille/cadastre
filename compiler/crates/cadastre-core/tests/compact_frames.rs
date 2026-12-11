//! `frames: compact`: the frames ranked one by one, each as small as its own edges make it.

use cadastre_core::{SourceFile, build, compile};

const REGISTRY: &str = r#"
system billing {
  database ledger { -> relay : tcp/1 [flow] }
  app invoices
}
app relay { -> invoices : tcp/1 [flow] }
"#;

fn dot(render: &str) -> String {
    let views = format!(
        "view v {{\n  title: \"v\"\n  select app, database group-by system\n  edges [flow]\n  render dot {{ {render} }}\n}}\n"
    );
    let c = compile(&[
        SourceFile { path: "a.ca".into(), text: REGISTRY.into() },
        SourceFile { path: "v.cav".into(), text: views },
    ]);
    build(&c, None).0.into_iter().find(|o| o.format == "dot").unwrap().content
}

#[test]
fn ranked_frame_by_frame() {
    assert!(dot("").contains("newrank=true"));
    assert!(dot("frames: spread").contains("newrank=true"));
    assert!(!dot("frames: compact").contains("newrank"));
}
