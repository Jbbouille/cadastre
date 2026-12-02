//! The site of an audience: what it publishes of a project, and above all what it does not.

use std::collections::{BTreeSet, HashMap};
use std::path::Path;

use cadastre_core::audience::{Audience, WITHHELD, publish};
use cadastre_core::{Compilation, SourceFile, compile, site};
use serde_json::Value;

/// A registry whose infrastructure is named so that it is found anywhere it leaks: every name,
/// address and text of what the audience does not read holds `zz`, and nothing else does.
const REGISTRY: &str = r#"
team apps-team { label: "Applications" }
team zz-team-is-published { label: "Infrastructure" }

site zz-dc {
  hosting: on-prem
  owner: zz-team-is-published
  description: "zz the datacenter"
  rack zz-rack { units: 42 }
  firewall zz-fw {
    rack: zz-rack
    u: 30
    interface zz-wan { ip: 203.0.113.66 }
    interface zz-lan { subnet: zz-subnet, ip: 10.66.1.1 }
  }
  switch zz-sw {
    interface zz-p1 { peer: zz-web }
    interface zz-p2 { peer: zz-db }
    interface zz-p3 { peer: zz-fw.zz-lan }
  }
  network zz-net {
    subnet zz-subnet {
      cidr: 10.66.1.0/24
      server zz-web { os: debian12, ip: 10.66.1.10, rack: zz-rack, u: 10 }
      server zz-db { ip: 10.66.1.20 }
    }
  }
}

site zz-cloud {
  hosting: cloud
  vpc zz-vpc {
    egress: [zz-nat]
    router zz-nat
    subnet zz-front { cidr: 10.66.9.0/24, server zz-edge { ip: 10.66.9.10 } }
  }
}

data order { classification: personal }

system sales {
  owner: apps-team
  description: "Sales and orders"
  app shop {
    label: "Web shop"
    on: zz-web
    port: 8443
    -> orders : https/443 [flow] { carries: [order], through: [zz-fw], exchange: push }
    -> pay : https/443 [flow] { carries: [order] }
  }
  app orders {
    on: [zz-web, zz-edge]
    -> ordersdb : tcp/5432 [flow] as F-001 { carries: [order] }
  }
  database ordersdb { on: zz-db, stores: [order] }
  process ordering {
    participants: [shop, orders, ordersdb]
    step shop -> orders
    step orders -> ordersdb
  }
}

saas pay { owner: apps-team, vendor: "Pay" }
"#;

const VIEWS: &str = r#"
view apps {
  title: "Applications"
  description: "The apps and their flows."
  select app, database, saas group-by system
  edges [flow]
  render svg
}

view systems {
  select system
  edges lift([flow], via: parent)
  render svg
}

view ordering {
  select app, database
  edges process(ordering)
  render sequence
}

view zz-servers {
  title: "zz the servers"
  select server group-by site > subnet
  edges lift([flow], via: on)
  render svg
}

view zz-by-site {
  select app group-by site
  edges [flow]
  render svg
}

view zz-hosting {
  select app, server
  edges [on]
  render svg
}

view zz-way {
  select app, firewall
  edges [flow], through: show
  render svg
}

view zz-racks {
  select server, firewall
  render racks
}

// Apps only, chosen by the name of a firewall.
view behind-the-firewall {
  select app where failures has zz-fw
  render svg
}
"#;

const CHECKS: &str = r#"
check owned {
  select system where not exists(owner)
  expect none
  message: "every system has an owner"
}

check hosted {
  select app where not exists(on)
  expect none
}

check zz-racked {
  select server where not exists(rack)
  expect none
  severity: warning
}

// On apps only, written with the name of a firewall.
check through-the-firewall {
  select app
  edges [flow] where target = orders
  expect all through has zz-fw
}

// On edges, without a select: every kind is selected, and its result names apps only.
check paid {
  edges [flow] where target.kind = saas
  expect all carries has order
}

// The same, its result naming servers.
check zz-cabled {
  edges peer
  expect some
}

check versioned {
  select app where not exists(version)
  expect none
  severity: warning
}
"#;

fn fixture() -> Vec<SourceFile> {
    vec![
        SourceFile { path: "registry.ca".into(), text: REGISTRY.into() },
        SourceFile { path: "views.cav".into(), text: VIEWS.into() },
        SourceFile { path: "checks.cac".into(), text: CHECKS.into() },
    ]
}

fn applications() -> Audience {
    Audience {
        name: "applications".into(),
        title: Some("Applications and data".into()),
        description: Some("What the business reads".into()),
        kinds: Some(
            ["system", "app", "job", "database", "saas", "data", "team", "actor", "process", "channel", "component"]
                .map(str::to_owned)
                .to_vec(),
        ),
        hide: Vec::new(),
    }
}

/// The site of a compilation, with its diagrams as DOT in the pages (what a browser draws).
fn site_of(compilation: &Compilation, files: &[SourceFile]) -> HashMap<String, String> {
    let options = site::Options {
        name: "Acme",
        svgs: &HashMap::new(),
        elements: &HashMap::new(),
        viz: Some("viz.js"),
        playground: false,
        language: cadastre_core::Language::En,
    };
    site::build(compilation, files, &options).into_iter().map(|f| (f.path, f.content)).collect()
}

fn errors(compilation: &Compilation) -> Vec<String> {
    compilation
        .diagnostics
        .iter()
        .filter(|d| d.severity == cadastre_core::Severity::Error)
        .map(|d| d.message.clone())
        .collect()
}

fn json(site: &HashMap<String, String>, path: &str) -> Value {
    serde_json::from_str(site.get(path).unwrap_or_else(|| panic!("no {path}"))).unwrap()
}

#[test]
fn nothing_of_what_is_not_published_is_in_the_site() {
    let files = fixture();
    let whole = compile(&files);
    assert_eq!(errors(&whole), Vec::<String>::new());
    let published = publish(&whole, &files, &applications()).unwrap();
    let site = site_of(&published, &files);
    let mut leaks = Vec::new();
    for (path, content) in &site {
        for (number, line) in content.lines().enumerate() {
            // The team is of a published kind: its name is the one thing in `zz` to be there.
            let line = line.replace("zz-team-is-published", "");
            if line.contains("zz") || line.contains("10.66.") || line.contains("203.0.113.") || line.contains(WITHHELD)
            {
                leaks.push(format!("{path}:{}: {}", number + 1, line.trim().chars().take(160).collect::<String>()));
            }
        }
    }
    assert!(leaks.is_empty(), "{} line(s) leak:\n{}", leaks.len(), leaks.join("\n"));
    // And the whole project does hold them: the test looks for something.
    let everything = site_of(&whole, &files);
    assert!(everything["api/resources.json"].contains("zz-web"));
}

#[test]
fn an_audience_reads_its_kinds_and_what_they_say_of_each_other() {
    let files = fixture();
    let whole = compile(&files);
    let published = publish(&whole, &files, &applications()).unwrap();
    let site = site_of(&published, &files);

    // The resources of its kinds, less the one within a server.
    let ids: BTreeSet<String> = json(&site, "api/resources.json")
        .as_array()
        .unwrap()
        .iter()
        .map(|r| r["id"].as_str().unwrap().to_owned())
        .collect();
    let expected = [
        "apps-team",
        "order",
        "pay",
        "sales",
        "sales.ordering",
        "sales.orders",
        "sales.ordersdb",
        "sales.shop",
        "zz-team-is-published",
    ];
    assert_eq!(ids, expected.iter().map(|s| (*s).to_owned()).collect());
    assert!(!site.contains_key("resources/zz-dc.html"));
    assert!(!site.contains_key("api/kinds/server.json"));

    // An app: its own keys, its links, and nothing of where it runs.
    let shop = json(&site, "api/resources/sales.shop.json");
    assert_eq!(shop["attributes"]["port"], "8443");
    assert!(shop["attributes"].get("on").is_none());
    assert!(shop["references"].get("on").is_none());
    assert_eq!(shop["site"], Value::Null);
    assert_eq!(shop["owner"], "apps-team");
    // What it depends on, among what is published: the server it runs on is not said.
    assert_eq!(shop["failures"], serde_json::json!(["sales.orders", "sales.ordersdb", "pay"]));
    let to_orders = &shop["outgoing"][0];
    assert_eq!(to_orders["with"], "sales.orders");
    assert_eq!(to_orders["port"], "https/443");
    assert_eq!(to_orders["carries"], serde_json::json!(["order"]));
    assert_eq!(to_orders["through"], serde_json::json!([]));
    assert_eq!(to_orders["through_steps"], serde_json::json!([]));
    assert!(to_orders["attributes"].get("through").is_none());
    assert_eq!(to_orders["attributes"]["exchange"], "push");
    // What depends on what, among what is published.
    let orders = json(&site, "api/resources/sales.orders.json");
    assert_eq!(orders["failures"], serde_json::json!(["sales.ordersdb"]));

    // The counts are those of the site.
    let project = json(&site, "api/project.json");
    assert_eq!(project["resources"], 9);
    assert_eq!(project["links"], 3);
    assert!(project["kinds"].get("server").is_none());
    assert_eq!(project["diagnostics"], serde_json::json!([]));
    assert_eq!(project["files"], serde_json::json!(["registry.ca", "views.cav", "checks.cac"]));
}

#[test]
fn a_view_is_published_whole_or_not_at_all() {
    let files = fixture();
    let whole = compile(&files);
    let published = publish(&whole, &files, &applications()).unwrap();
    let site = site_of(&published, &files);
    let names = |list: &Value| -> Vec<String> {
        list.as_array().unwrap().iter().map(|v| v["name"].as_str().unwrap().to_owned()).collect()
    };
    assert_eq!(names(&json(&site, "api/views.json")["views"]), ["apps", "systems", "ordering"]);
    assert!(site.contains_key("views/apps.html"));
    assert!(!site.contains_key("views/zz-servers.html"));
    assert!(!site.contains_key("api/views/zz-by-site.json"));
    // The edges of a view published: what they carry, not what they go through.
    let apps = json(&site, "api/views/apps.json");
    let edge = apps["edges"].as_array().unwrap().iter().find(|e| e["target"] == "sales.orders").unwrap();
    assert_eq!(edge["carries"], serde_json::json!(["order"]));
    assert_eq!(edge["through"], serde_json::json!([]));
    // The author is told what is left out, and why; the site is not.
    let withheld = &published.audience().unwrap().withheld;
    let why: HashMap<&str, &str> = withheld.views.iter().map(|(name, why)| (name.as_str(), why.as_str())).collect();
    assert_eq!(why["zz-servers"], "it draws server zz-dc.zz-net.zz-subnet.zz-web");
    assert_eq!(why["zz-by-site"], "it frames site zz-dc");
    assert_eq!(why["zz-hosting"], "it draws server zz-dc.zz-net.zz-subnet.zz-web");
    assert!(why.contains_key("zz-way") && why.contains_key("zz-racks"));
    assert_eq!(why["behind-the-firewall"], "it is written with the name of firewall zz-dc.zz-fw");
    assert_eq!((withheld.resources, withheld.links), (18, 0));

    // The checks: those on its kinds, when their result names nothing else.
    assert_eq!(names(&json(&site, "api/checks.json")), ["owned", "hosted", "paid", "versioned"]);
    let reasons: HashMap<&str, &str> =
        withheld.checks.iter().map(|(name, why)| (name.as_str(), why.as_str())).collect();
    assert_eq!(reasons["zz-racked"], "it selects the kind server");
    assert_eq!(reasons["zz-cabled"], "its edges are between resources that are not published");
    assert_eq!(reasons["through-the-firewall"], "it is written with the name of firewall zz-dc.zz-fw");
}

#[test]
fn the_site_says_which_audience_it_is_for() {
    let files = fixture();
    let whole = compile(&files);
    let site = site_of(&publish(&whole, &files, &applications()).unwrap(), &files);
    let index = json(&site, "api/index.json");
    assert_eq!(index["audience"]["name"], "applications");
    assert_eq!(index["audience"]["title"], "Applications and data");
    assert_eq!(index["audience"]["partial"], true);
    assert_eq!(index["audience"]["kinds"][0], "actor");
    assert_eq!(index["_links"]["audience"]["href"], "audience.json");
    assert_eq!(index["resources"], 9);
    assert_eq!(index["views"], 3);
    let audience = json(&site, "api/audience.json");
    assert_eq!(audience["name"], "applications");
    assert_eq!(audience["partial"], true);
    assert!(site["audience.html"].contains("Applications and data"));
    assert!(site["index.html"].contains("audience.html"));
    // The schema is that of the project: a kind not published is marked, without resources.
    let schema = json(&site, "api/schema.json");
    assert_eq!(schema["kinds"]["server"]["published"], false);
    assert!(schema["kinds"]["server"].get("_links").is_none());
    assert!(schema["kinds"]["app"].get("published").is_none());
    let kinds = json(&site, "api/kinds.json");
    assert!(kinds["kinds"].as_array().unwrap().iter().all(|k| k["kind"] != "server"));

    // An audience reading everything: the site of the project, saying so.
    let everything = Audience { name: "everything".into(), ..Audience::default() };
    let site = site_of(&publish(&whole, &files, &everything).unwrap(), &files);
    let index = json(&site, "api/index.json");
    assert_eq!(index["audience"]["partial"], false);
    assert_eq!(index["audience"]["kinds"], Value::Null);
    assert!(site.contains_key("resources/zz-dc.html"));
    assert_eq!(json(&site, "api/project.json")["files"].as_array().unwrap().len(), 3);

    // No audience: the site as it has always been.
    let site = site_of(&whole, &files);
    assert!(json(&site, "api/index.json").get("audience").is_none());
    assert!(!site.contains_key("audience.html") && !site.contains_key("api/audience.json"));
}

#[test]
fn the_keys_an_audience_hides_are_in_no_record_and_no_drawing() {
    let mut files = fixture();
    // Views written with a key: the one hidden says which apps have it.
    files[1].text.push_str(
        "\nview with-a-port {\n  select app where exists(port)\n  render svg\n}\nview vendors {\n  select saas\n  render svg { node_labels: [vendor] }\n}\n",
    );
    files[2]
        .text
        .push_str("\ncheck ported {\n  select app where not exists(port)\n  expect none\n  severity: warning\n}\n");
    let whole = compile(&files);
    assert_eq!(errors(&whole), Vec::<String>::new());
    let audience = Audience { hide: vec!["port".into(), "exchange".into(), "portt".into()], ..applications() };
    let published = publish(&whole, &files, &audience).unwrap();
    let site = site_of(&published, &files);
    // On the resources and on the links.
    let shop = json(&site, "api/resources/sales.shop.json");
    assert!(shop["attributes"].get("port").is_none());
    assert_eq!(shop["attributes"]["label"], "Web shop");
    assert!(shop["outgoing"][0]["attributes"].get("exchange").is_none());
    assert_eq!(shop["outgoing"][0]["port"], "https/443");
    assert!(!site["resources/sales.shop.html"].contains("8443"));
    assert!(site.values().all(|content| !content.contains("8443")));
    // The views and the checks written with the key are left out; the others are published.
    let withheld = &published.audience().unwrap().withheld;
    let why: HashMap<&str, &str> = withheld.views.iter().map(|(name, why)| (name.as_str(), why.as_str())).collect();
    assert_eq!(why["with-a-port"], "it is written with the key port");
    assert!(site.contains_key("views/vendors.html") && site["views/vendors.html"].contains("Pay"));
    assert_eq!(withheld.checks.last().unwrap(), &("ported".to_owned(), "it is written with the key port".to_owned()));
    // A key nothing has is said to the author.
    assert_eq!(withheld.unused_keys, ["portt"]);
    // The site says which keys it does not publish.
    let record = json(&site, "api/audience.json");
    assert_eq!(record["hide"], serde_json::json!(["exchange", "port", "portt"]));
    assert!(site["audience.html"].contains("<code>port</code>"));

    // The keys alone: every kind, and a part of the project all the same.
    let files = fixture();
    let whole = compile(&files);
    let addresses =
        Audience { name: "no-address".into(), hide: vec!["ip".into(), "cidr".into()], ..Audience::default() };
    let published = publish(&whole, &files, &addresses).unwrap();
    let site = site_of(&published, &files);
    let index = json(&site, "api/index.json");
    assert_eq!(index["audience"]["partial"], true);
    assert_eq!(index["audience"]["kinds"], Value::Null);
    assert_eq!(index["resources"], json(&site_of(&whole, &files), "api/index.json")["resources"]);
    assert!(site.contains_key("resources/zz-dc.zz-net.zz-subnet.zz-web.html"));
    assert!(site.contains_key("views/zz-servers.html"));
    let leaking: Vec<&String> = site
        .iter()
        .filter(|(_, content)| content.contains("10.66.") || content.contains("203.0.113."))
        .map(|(path, _)| path)
        .collect();
    assert!(leaking.is_empty(), "{leaking:?}");
    let schema = json(&site, "api/schema.json");
    assert!(schema["kinds"]["server"].get("published").is_none());
}

/// The options of a view `render` reads, by name, as published.
fn option(compilation: &Compilation, view: &str, key: &str) -> Option<String> {
    let view = compilation.plans.views.iter().find(|v| v.name == view)?;
    view.render.as_ref()?.options.iter().find(|o| o.key == key).map(|o| o.value.raw.clone())
}

#[test]
fn a_hidden_key_shown_in_a_column_or_a_label_is_taken_out_of_the_view() {
    let mut files = fixture();
    files[1].text.push_str(concat!(
        "
view ports-table {
  select app
  render html { columns: [label, port, \"port as Port\", description] }
}
",
        "view only-ports {
  select app
  render html { columns: [port, \"count(port) as Ports\"] }
}
",
        "view labelled {
  select app
  edges [flow]
  render svg { node_labels: [label, port], edge_labels: [port, exchange] }
}
",
        "view by-port {
  select app
  render html { group: port }
}
",
    ));
    let whole = compile(&files);
    assert_eq!(errors(&whole), Vec::<String>::new());
    let audience = Audience { hide: vec!["port".into(), "exchange".into()], ..applications() };
    let published = publish(&whole, &files, &audience).unwrap();
    // Published without the key: a column, a label of the nodes, a label of the edges.
    assert_eq!(option(&published, "ports-table", "columns").as_deref(), Some("[label, description]"));
    assert_eq!(option(&published, "labelled", "node_labels").as_deref(), Some("[label]"));
    assert_eq!(option(&published, "labelled", "edge_labels").as_deref(), Some("[]"));
    // A table of hidden keys only would be another table; a pivot on one says its values.
    let withheld = &published.audience().unwrap().withheld;
    let why: HashMap<&str, &str> = withheld.views.iter().map(|(name, why)| (name.as_str(), why.as_str())).collect();
    assert_eq!(why["only-ports"], "every column of it is a key that is not published");
    assert_eq!(why["by-port"], "it is written with the key port");
    let site = site_of(&published, &files);
    assert!(site.contains_key("views/ports-table.html") && site.contains_key("views/labelled.html"));
    // Its readers are told, on its page and in its record; the author, in the publication.
    assert_eq!(json(&site, "api/views/ports-table.json")["without_keys"], serde_json::json!(["port"]));
    assert_eq!(json(&site, "api/views/labelled.json")["without_keys"], serde_json::json!(["exchange", "port"]));
    assert!(site["views/ports-table.html"].contains("Published without the keys this site does not publish, taken out of its columns or its labels: <code>port</code>"));
    assert_eq!(published.audience().unwrap().without_keys["ports-table"], ["port"]);
    // A view showing no hidden key says nothing of the kind.
    assert!(json(&site, "api/views/apps.json").get("without_keys").is_none());
    assert!(!site["views/apps.html"].contains("Published without the keys"));
    assert!(site.values().all(|content| !content.contains("8443")));
    // The whole project keeps the view as written.
    assert_eq!(
        option(&whole, "ports-table", "columns").as_deref(),
        Some("[label, port, \"port as Port\", description]")
    );
}

#[test]
fn a_view_is_judged_on_the_names_it_is_written_with_not_on_its_own() {
    let mut files = fixture();
    files[0].text.push_str(
        "
site hq { hosting: on-prem }
",
    );
    files[1].text.push_str(concat!(
        // Named as a site not published, and so is its zone: neither names it.
        "
view hq {
  title: \"Headquarters\"
  select app
  zone hq \"Headquarters\" [sales.shop]
  render svg
}
",
        // A zone named as a site, chosen by the server its apps run on: the server is the reason.
        "view zoned {
  select app
  zone zz-dc \"Datacenter\" where on has zz-web
  render svg
}
",
    ));
    let whole = compile(&files);
    assert_eq!(errors(&whole), Vec::<String>::new());
    let published = publish(&whole, &files, &applications()).unwrap();
    let withheld = &published.audience().unwrap().withheld;
    let why: HashMap<&str, &str> = withheld.views.iter().map(|(name, why)| (name.as_str(), why.as_str())).collect();
    assert!(!why.contains_key("hq"), "{:?}", why.get("hq"));
    assert!(published.plans.views.iter().any(|v| v.name == "hq"));
    assert_eq!(why["zoned"], "it is written with the name of server zz-dc.zz-net.zz-subnet.zz-web");
    // The views of the fixture keep their reasons.
    assert_eq!(why["behind-the-firewall"], "it is written with the name of firewall zz-dc.zz-fw");
}

#[test]
fn the_page_before_the_sites_lists_the_audiences() {
    let files = fixture();
    let whole = compile(&files);
    let everything = publish(&whole, &files, &Audience { name: "everything".into(), ..Audience::default() }).unwrap();
    let applications = publish(&whole, &files, &applications()).unwrap();
    let landing: HashMap<String, String> = site::landing(
        "Acme",
        &[applications.audience().unwrap(), everything.audience().unwrap()],
        cadastre_core::Language::En,
    )
    .into_iter()
    .map(|f| (f.path, f.content))
    .collect();
    let page = &landing["index.html"];
    assert!(page.contains("<a class=\"card audience\" href=\"applications/index.html\" data-audience=\"applications\"><h3>Applications and data</h3><p>What the business reads</p>"));
    assert!(page.contains("href=\"everything/index.html\""));
    assert!(page.contains("The whole project."));
    assert!(landing.contains_key("site.css"));
    // The same for a client; nothing of the registry in either.
    let list = json(&landing, "audiences.json");
    assert_eq!(list["format"], "cadastre-audiences");
    assert_eq!(list["audiences"][0]["name"], "applications");
    assert_eq!(list["audiences"][0]["partial"], true);
    assert_eq!(list["audiences"][0]["_links"]["api"]["href"], "applications/api/index.json");
    assert_eq!(list["audiences"][1]["kinds"], Value::Null);
    assert!(landing.values().all(|content| !content.contains("zz")));
}

#[test]
fn an_unknown_kind_is_an_error() {
    let files = fixture();
    let whole = compile(&files);
    let audience =
        Audience { name: "apps".into(), kinds: Some(vec!["app".into(), "sever".into()]), ..Audience::default() };
    assert_eq!(publish(&whole, &files, &audience).unwrap_err(), "audience apps: unknown kind sever");
    // A resource is published with what it is within: its qualified name holds their names.
    let audience = Audience { name: "servers".into(), kinds: Some(vec!["server".into()]), ..Audience::default() };
    let published = publish(&whole, &files, &audience).unwrap();
    assert_eq!(published.ids().count(), 0);
    assert_eq!(
        published.audience().unwrap().withheld.within,
        ["zz-dc.zz-net.zz-subnet.zz-web", "zz-dc.zz-net.zz-subnet.zz-db", "zz-cloud.zz-vpc.zz-front.zz-edge"]
    );
    // A group of kinds stands for its kinds.
    let audience = Audience { name: "ends".into(), kinds: Some(vec!["flow_endpoint".into()]), ..Audience::default() };
    let published = publish(&whole, &files, &audience).unwrap();
    assert!(published.audience().unwrap().kinds.as_ref().unwrap().contains("saas"));
}

#[test]
fn a_project_with_errors_publishes_no_view_and_no_message() {
    let mut files = fixture();
    // A name designating two servers resolves to none of them: an error, and a key written with
    // the name of resources not published.
    files[0].text.push_str(
        "\nsite zz-a { network zz-n1 { subnet zz-s1 { server zz-twin } } }\nsite zz-b { network zz-n2 { subnet zz-s2 { server zz-twin } } }\napp broken { owner: apps-team, version: 1.0.0, on: zz-twin }\n",
    );
    let whole = compile(&files);
    assert!(!errors(&whole).is_empty());
    let site = site_of(&publish(&whole, &files, &applications()).unwrap(), &files);
    let project = json(&site, "api/project.json");
    assert_eq!(project["views"], serde_json::json!([]));
    assert_eq!(project["checks"], serde_json::json!([]));
    assert_eq!(project["diagnostics"].as_array().unwrap().len(), 1);
    assert_eq!(project["diagnostics"][0]["message"], "the project has errors");
    assert_eq!(
        json(&site, "api/resources/broken.json")["attributes"],
        serde_json::json!({ "owner": "apps-team", "version": "1.0.0" })
    );
    let naming: Vec<&String> = site
        .iter()
        .filter(|(_, content)| content.replace("zz-team-is-published", "").contains("zz"))
        .map(|(path, _)| path)
        .collect();
    assert!(naming.is_empty(), "{naming:?}");
}

/// Every `.ca`, `.cav`, `.cac` and `.csv` of a folder of `examples/`.
fn example(name: &str) -> Vec<SourceFile> {
    fn read(dir: &Path, root: &Path, files: &mut Vec<SourceFile>) {
        let mut entries: Vec<_> = std::fs::read_dir(dir).unwrap().map(|e| e.unwrap().path()).collect();
        entries.sort();
        for path in entries {
            if path.is_dir() {
                read(&path, root, files);
            } else if matches!(path.extension().and_then(|e| e.to_str()), Some("ca" | "cav" | "cac" | "csv")) {
                let relative = path.strip_prefix(root).unwrap().to_string_lossy().replace('\\', "/");
                files.push(SourceFile { path: relative, text: std::fs::read_to_string(&path).unwrap() });
            }
        }
    }
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../examples").join(name);
    let mut files = Vec::new();
    read(&root, &root, &mut files);
    files
}

/// The words of a text that can be a name: letters, digits, `.`, `-`, `_`.
fn words(text: &str) -> impl Iterator<Item = &str> {
    text.split(|c: char| !(c.is_alphanumeric() || matches!(c, '.' | '-' | '_')))
        .map(|w| w.trim_matches('.'))
        .filter(|w| !w.is_empty())
}

/// The examples, for the audience of the applications: no qualified name, address or network of
/// a resource it does not read in any file of its site.
#[test]
fn the_examples_published_for_the_applications_keep_their_infrastructure() {
    for name in ["reference", "retail", "tangled"] {
        let files = example(name);
        let whole = compile(&files);
        assert_eq!(errors(&whole), Vec::<String>::new(), "{name}");
        let published = publish(&whole, &files, &applications()).unwrap();
        let publication = published.audience().unwrap();
        // What must not be read: the qualified names of the resources not published, when they
        // can be told from a word (two names at least, or a digit or a hyphen in it), and their
        // addresses.
        let registry = &whole.registry;
        let shown: BTreeSet<String> = published.ids().map(|id| registry.qualified_name(id)).collect();
        let shown_names: BTreeSet<&str> = published.ids().map(|id| registry.resource(id).name.as_str()).collect();
        let mut secrets: BTreeSet<String> = BTreeSet::new();
        for id in registry.ids().filter(|&id| !publication.is_published(id)) {
            let resource = registry.resource(id);
            let qualified = registry.qualified_name(id);
            let telling = qualified.contains('.') || qualified.chars().any(|c| c.is_ascii_digit() || c == '-');
            if telling && !shown.contains(&qualified) && !shown_names.contains(qualified.as_str()) {
                secrets.insert(qualified);
            }
            for key in ["ip", "cidr", "public_ip"] {
                if let Some(attribute) = resource.attribute(key) {
                    secrets.insert(attribute.value.raw.clone());
                }
            }
        }
        assert!(secrets.len() > 5, "{name}: {} secrets", secrets.len());
        // The texts of the authors are published as written: a description naming a server is
        // theirs to mind. The words they wrote on what is published are not counted.
        let mut written: BTreeSet<String> = BTreeSet::new();
        for id in published.ids() {
            for attribute in &whole.registry.resource(id).attributes {
                if matches!(attribute.key.as_str(), "description" | "label" | "question" | "note") {
                    written.extend(words(&attribute.value.raw).map(str::to_owned));
                }
            }
        }
        for view in &whole.plans.views {
            written.extend(words(&view.title()).map(str::to_owned));
            written.extend(words(&view.description().unwrap_or_default()).map(str::to_owned));
        }
        let site = site_of(&published, &files);
        assert!(site.len() > 20, "{name}");
        let mut leaks = BTreeSet::new();
        for (path, content) in &site {
            assert!(!content.contains(WITHHELD), "{name}: {path} names a resource not published");
            // The guide for agents is the same in every site: its examples are not the project.
            for word in words(content).filter(|_| path != "api/AGENTS.md") {
                if secrets.contains(word) && !written.contains(word) {
                    leaks.insert(format!("{path}: {word}"));
                }
            }
        }
        assert!(
            leaks.is_empty(),
            "{name}: {} leak(s):\n{}",
            leaks.len(),
            leaks.into_iter().collect::<Vec<_>>().join("\n")
        );
    }
}
