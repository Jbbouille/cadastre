//! The site of a project: its pages and its JSON model.

use std::collections::HashMap;

use cadastre_core::{SourceFile, compile, site};

const REGISTRY: &str = r#"
team ops
site dc1 {
  hosting: on-prem
  owner: ops
  network lan { subnet apps { cidr: 10.0.1.0/24, server web01 { ip: 10.0.1.10, interface eth0 { } } } }
}
server spare
site cloud1 { hosting: cloud, owner: ops }
data order
system sales {
  owner: ops
  description: "Sales and orders"
  app shop { label: "Web shop", on: web01, -> orders : https/443 [flow] { carries: [order] } }
  app orders { on: web01 }
}
"#;

const VIEWS: &str = "view apps {\n  title: \"Applications\"\n  description: \"The apps and their flows.\"\n  select app group-by system\n  edges [flow]\n  render svg\n}\nview trail {\n  select app\n  edges path(shop, orders)\n  render traversal\n}\n";
const CHECKS: &str = "check owned {\n  select system where not exists(owner)\n  expect none\n  message: \"every system has an owner\"\n}\ncheck labeled {\n  select app where not exists(label)\n  expect none\n  severity: info\n  message: \"an app without a label\"\n}\n";

fn files() -> Vec<SourceFile> {
    vec![
        SourceFile { path: "a.ca".into(), text: REGISTRY.into() },
        SourceFile { path: "v.cav".into(), text: VIEWS.into() },
        SourceFile { path: "c.cac".into(), text: CHECKS.into() },
    ]
}

fn built(svgs: &HashMap<String, String>, viz: Option<&str>) -> HashMap<String, String> {
    let files = files();
    let c = compile(&files);
    let options = site::Options {
        name: "Acme",
        svgs,
        elements: &Default::default(),
        viz,
        playground: true,
        language: cadastre_core::Language::En,
    };
    site::build(&c, &files, &options).into_iter().map(|f| (f.path, f.content)).collect()
}

#[test]
fn the_pages_and_the_api() {
    let mut svgs = HashMap::new();
    svgs.insert(
        "apps".to_owned(),
        "<?xml version=\"1.0\"?>\n<svg width=\"10pt\" height=\"5pt\" viewBox=\"0 0 10 5\"><g/></svg>".to_owned(),
    );
    let site = built(&svgs, None);
    for path in [
        "index.html",
        "browse.html",
        "checks.html",
        "api.html",
        "site.css",
        "site.js",
        "views/apps.html",
        "resources/sales.shop.html",
        "resources/dc1.lan.apps.web01.html",
        "api/project.json",
        "api/resources.json",
        "api/resources/sales.shop.json",
        "api/views/apps.json",
        "api/checks.json",
        "api/search.json",
        "api/links.json",
    ] {
        assert!(site.contains_key(path), "{path} missing: {:?}", site.keys().collect::<Vec<_>>());
    }
    let home = &site["index.html"];
    assert!(home.contains("Applications") && home.contains("The apps and their flows."), "{home}");
    // The thumbnail is the file of the diagram, loaded lazily: a light home page.
    assert!(home.contains("<img src=\"views/apps.svg\" alt=\"\" loading=\"lazy\">"), "{home}");
    assert!(site["views/apps.svg"].contains("viewBox=\"0 0 10 5\""));
    assert!(home.contains("href=\"playground/\""), "{home}");
    // The composer of views: a new view from the home page, a view changed from its page, a view
    // around a resource from its page.
    assert!(home.contains("href=\"playground/compose.html#new\""), "{home}");
    // The API leads to the compiler and the sources of the project, to compute a path.
    let index: serde_json::Value = serde_json::from_str(&site["api/index.json"]).unwrap();
    assert_eq!(index["_links"]["compiler"]["href"], "../playground/cadastre.js");
    assert_eq!(index["_links"]["sources"]["href"], "../playground/project.json");
    assert_eq!(index["_links"]["path"]["templated"], true);
    assert!(site["views/apps.html"].contains("href=\"../playground/compose.html#view=apps\""));
    assert!(site["resources/sales.shop.html"].contains("href=\"../playground/compose.html#around=sales.shop\""));
    // The check of severity info that fails is to know, not failing.
    assert!(home.contains("2 checks · 1 to know</a>"), "{home}");
    let checks = &site["checks.html"];
    assert!(checks.contains("<section class=\"check info\">") && checks.contains("to know</span>"), "{checks}");
    // What an incomplete resource misses, on its page; the site of an app through `on`.
    let spare = &site["resources/spare.html"];
    assert!(spare.contains("<p class=\"tag\">incomplete</p>"), "{spare}");
    assert!(spare.contains("<li>no owner, neither written nor inherited</li>"), "{spare}");
    let shop_record: serde_json::Value = serde_json::from_str(&site["api/resources/sales.shop.json"]).unwrap();
    assert_eq!(shop_record["site"], "dc1");
    // The sites by hosting, when there are several kinds of them.
    assert!(
        home.contains(
            "<a href=\"browse.html#site\"><b>2</b> sites</a> <span class=\"muted\">(1 cloud, 1 on-prem)</span>"
        ),
        "{home}"
    );
    // The sites by their hosting, the systems in columns; one file of views: no folder.
    assert!(home.contains("<details class=\"hosting\" open><summary>on-prem <span class=\"count\">1</span>"), "{home}");
    assert!(
        home.contains(
            "<h2>Systems <span class=\"count\">1</span></h2>
<ul class=\"grid\">"
        ),
        "{home}"
    );
    assert!(!home.contains("class=\"folder\""), "{home}");
    // The resources: a filter, each kind folding.
    assert!(site["browse.html"].contains("<input id=\"filter\""));
    assert!(
        site["browse.html"]
            .contains("<details class=\"fold kind\" id=\"app\" data-open=\"true\" data-count=\"2\" open>")
    );
    // What runs in a site: the apps on its servers, at any depth.
    let dc1: serde_json::Value = serde_json::from_str(&site["api/resources/dc1.json"]).unwrap();
    assert_eq!(dc1["runs_here"], serde_json::json!(["sales.orders", "sales.shop"]));
    assert!(site["resources/dc1.html"].contains("Runs here"));
    // The API described, with live examples.
    let api = &site["api.html"];
    assert!(api.contains("href=\"api/resources/") && api.contains("href=\"api/views/apps.json\""), "{api}");
    assert!(api.contains("api/resources/&lt;id&gt;.json") && !api.contains("&amp;lt;"), "{api}");
    assert_eq!(shop_record["outgoing"][0]["through_steps"], serde_json::json!([]));
    // The interface is on the page of its server, not in the index.
    let browse = &site["browse.html"];
    assert!(!browse.contains("id=\"interface\""), "{browse}");
    assert!(site["resources/dc1.lan.apps.web01.html"].contains("eth0"));
    // A view rendered as a traversal shows it first, the graph after.
    let trail = &site["views/trail.html"];
    let own = trail.find("<figure class=\"diagram\"><svg").expect("the traversal");
    assert!(trail[own..].contains("<h2>As a graph</h2>"), "{trail}");
    // Its boxes open the pages of their resources.
    assert!(trail[own..].contains("<a xlink:href=\"../resources/sales.shop.html\""), "{trail}");
    assert!(site.contains_key("views/trail.traversal.svg"));
    let shop = &site["resources/sales.shop.html"];
    assert!(shop.contains("<h1>") && shop.contains("Web shop"), "{shop}");
    assert!(shop.contains("href=\"../resources/sales.orders.html\""), "{shop}");
    assert!(shop.contains("https/443"), "{shop}");
    assert!(shop.contains("href=\"../views/apps.html\""), "{shop}");
    let view = &site["views/apps.html"];
    assert!(view.contains("<figure class=\"diagram wide\"><svg"), "{view}");
    assert!(view.contains("playground/#view=apps"), "{view}");
    // The links: a page each, from the tables of the resources and of the edges of the views.
    let link = &site["links/sales.shop--sales.orders--https-443.html"];
    assert!(link.contains("Web shop → orders"), "{link}");
    assert!(link.contains("(push), opening the connection.") || link.contains("opens the connection to"), "{link}");
    assert!(link.contains("href=\"../views/apps.html#edge-0\""), "{link}");
    assert!(shop.contains("href=\"../links/sales.shop--sales.orders--https-443.html\">https/443</a>"), "{shop}");
    assert!(view.contains("<tr id=\"edge-0\">"), "{view}");
    assert!(view.contains("<details class=\"fold\">"), "{view}");
    assert!(site["links.html"].contains("links/sales.shop--sales.orders--https-443.html"));
    // The breadcrumbs.
    assert!(shop.contains("<a href=\"../browse.html#app\">app</a> › "), "{shop}");
    assert!(view.contains("<a href=\"../index.html#views\">Views</a>"), "{view}");
    // The search finds the views too.
    let search: serde_json::Value = serde_json::from_str(&site["api/search.json"]).unwrap();
    assert!(search.as_array().unwrap().iter().any(|e| e["href"] == "views/apps.html"), "{search}");
    assert!(checks.contains("owned") && checks.contains("passed"), "{checks}");
    let project: serde_json::Value = serde_json::from_str(&site["api/project.json"]).unwrap();
    assert_eq!(project["name"], "Acme");
    assert_eq!(project["views"][0]["title"], "Applications");
}

#[test]
fn the_site_speaks_french_when_asked() {
    let files = files();
    let c = compile(&files);
    let svgs = HashMap::new();
    let options = site::Options {
        name: "Acme",
        svgs: &svgs,
        elements: &Default::default(),
        viz: None,
        playground: true,
        language: cadastre_core::Language::Fr,
    };
    let site: HashMap<String, String> =
        site::build(&c, &files, &options).into_iter().map(|f| (f.path, f.content)).collect();
    let home = &site["index.html"];
    assert!(
        home.contains("<html lang=\"fr\">") && home.contains(">Vues</a>") && home.contains(">Vérifications</a>"),
        "{home}"
    );
    assert!(home.contains("2 vérifications · 1 à connaître"), "{home}");
    assert!(home.contains("<li><a href=\"browse.html#app\"><b>2</b> apps</a></li>"), "{home}");
    assert!(home.contains(">Vignettes</button>") && site["browse.html"].contains("Filtrer les ressources"), "{home}");
    let shop = &site["resources/sales.shop.html"];
    assert!(shop.contains("<h2>Liens sortants") && shop.contains("<th>Vers</th>"), "{shop}");
    assert!(site["resources/dc1.html"].contains("Tourne ici"));
    assert!(site["checks.html"].contains("réussie"));
}

#[test]
fn a_view_without_svg_is_drawn_in_the_browser() {
    let site = built(&HashMap::new(), Some("playground/viz-standalone.js"));
    let view = &site["views/apps.html"];
    assert!(view.contains("data-viz=\"playground/viz-standalone.js\""), "{view}");
    assert!(view.contains("text/vnd.graphviz") && view.contains("digraph"), "{view}");
    // The nodes of the DOT link to the pages of their resources.
    assert!(view.contains("URL=\"../resources/sales.shop.html\""), "{view}");
    // Its edges lead to the pages of their links.
    assert!(view.contains("URL=\"../links/sales.shop--sales.orders--https-443.html\""), "{view}");
    // The page of a resource draws what it exchanges with, itself in bold.
    let shop = &site["resources/sales.shop.html"];
    assert!(shop.contains("<h2>Exchanges</h2>") && shop.contains("data-viz="), "{shop}");
    assert!(shop.contains("penwidth=2.5") && shop.contains("URL=\"../resources/sales.orders.html\""), "{shop}");
    // Nothing to draw for a resource without links.
    assert!(!site["resources/spare.html"].contains("Exchanges"));
    let none = built(&HashMap::new(), None);
    assert!(none["views/apps.html"].contains("<pre class=\"dot\">"));
}

#[test]
fn the_views_in_their_folders() {
    // The folder and the file of a view, or its `group`.
    let files = vec![
        SourceFile { path: "a.ca".into(), text: REGISTRY.into() },
        SourceFile {
            path: "apps.cav".into(),
            text: "view apps { select app }
view trail {
  group: \"Processes/Invoicing\"
  select app
}
"
            .into(),
        },
        SourceFile {
            path: "network/flows.cav".into(),
            text: "view flows { select app edges [flow] }
"
            .into(),
        },
        SourceFile {
            path: "network/subnets.cav".into(),
            text: "view subnets { select subnet }
"
            .into(),
        },
    ];
    let c = compile(&files);
    assert!(c.diagnostics.iter().all(|d| d.severity != cadastre_core::Severity::Error), "{:?}", c.diagnostics);
    let mut svgs = HashMap::new();
    // Much wider than a card: its start, at a size that reads.
    svgs.insert(
        "flows".to_owned(),
        "<svg width=\"2000pt\" height=\"100pt\" viewBox=\"0 0 2000 100\"></svg>".to_owned(),
    );
    let options = site::Options {
        name: "Acme",
        svgs: &svgs,
        elements: &Default::default(),
        viz: None,
        playground: false,
        language: cadastre_core::Language::En,
    };
    let site: HashMap<String, String> =
        site::build(&c, &files, &options).into_iter().map(|f| (f.path, f.content)).collect();
    let home = &site["index.html"];
    assert!(home.contains("<details class=\"folder\" id=\"views-network\" open>"), "{home}");
    assert!(home.contains("<summary><h4>flows</h4> <span class=\"count\">1</span></summary>"), "{home}");
    // A folder holding a single folder is one with it.
    assert!(
        home.contains(
            "id=\"views-Processes-Invoicing\" open>
<summary><h3>Processes › Invoicing</h3>"
        ),
        "{home}"
    );
    assert!(
        home.contains(
            "<div class=\"thumb crop\"><img src=\"views/flows.svg\" alt=\"\" loading=\"lazy\" style=\"width: 2240px\">"
        ),
        "{home}"
    );
    // The panel of the views, on the home page and on the page of a view, that view highlighted.
    assert!(
        home.contains("<aside class=\"side\"") && home.contains("<span class=\"count\">4</span></button>"),
        "{home}"
    );
    let flows = &site["views/flows.html"];
    assert!(flows.contains("<a href=\"../views/flows.html\" aria-current=\"page\">flows</a>"), "{flows}");
    assert!(
        flows.contains("<p class=\"crumbs\"><a href=\"../index.html#views\">Views</a> › <a href=\"../index.html#views-network\">network</a> › <a href=\"../index.html#views-network-flows\">flows</a> ›</p>"),
        "{flows}"
    );
    // Without the playground, no composer.
    assert!(!home.contains("compose.html"), "{home}");
    let trail: serde_json::Value = serde_json::from_str(&site["api/views/trail.json"]).unwrap();
    assert_eq!(trail["group"], "Processes/Invoicing");
}

/// A failing check is a rule broken, not a registry that cannot be drawn: its views are
/// published, and the check says it failed; an error of the registry keeps them out.
#[test]
fn a_failing_check_does_not_keep_the_views_from_being_drawn() {
    let build = |files: &[SourceFile]| -> (cadastre_core::Compilation, HashMap<String, String>) {
        let c = compile(files);
        let options = site::Options {
            name: "Acme",
            svgs: &Default::default(),
            elements: &Default::default(),
            viz: Some("viz.js"),
            playground: false,
            language: cadastre_core::Language::En,
        };
        let site = site::build(&c, files, &options).into_iter().map(|f| (f.path, f.content)).collect();
        (c, site)
    };
    let mut files = files();
    files[2].text.push_str("\ncheck versioned {\n  select app where not exists(version)\n  expect none\n}\n");
    let (c, site) = build(&files);
    // A diagnostic of severity error, and yet no error of the project.
    assert!(c.diagnostics.iter().any(|d| d.severity == cadastre_core::Severity::Error));
    assert!(!c.has_errors());
    assert!(site.contains_key("api/views/apps.json"));
    assert!(site["views/apps.html"].contains("text/vnd.graphviz"));
    assert!(!site["index.html"].contains("the views are not drawn"));
    let project: serde_json::Value = serde_json::from_str(&site["api/project.json"]).unwrap();
    assert_eq!(project["errors"], 0);
    let checks: serde_json::Value = serde_json::from_str(&site["api/checks.json"]).unwrap();
    let versioned = checks.as_array().unwrap().iter().find(|check| check["name"] == "versioned").unwrap();
    assert_eq!(versioned["result"], "failed");
    assert_eq!(versioned["failing"].as_array().unwrap().len(), 2);
    assert_eq!(checks[0]["result"], "passed");
    assert!(site["checks.html"].contains("<h2>versioned <span class=\"result\">failed</span></h2>"));

    // An error of the registry: no view, the checks not run.
    files[0].text.push_str("\napp lost { on: nowhere }\n");
    let (c, site) = build(&files);
    assert!(c.has_errors());
    assert!(!site.contains_key("api/views/apps.json"));
    assert!(site["index.html"].contains("the views are not drawn"));
    let project: serde_json::Value = serde_json::from_str(&site["api/project.json"]).unwrap();
    assert_eq!(project["errors"], 1);
    assert_eq!(project["checks"][0]["result"], "not run");
}
