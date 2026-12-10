//! The site of a project (`cadastre site`): pages for its readers, who never see a line of the
//! registry. A page per view and per resource, indexes, a search, and the JSON model under
//! `api/`. Static files: the host writes them, serves them, deploys them.
//!
//! The diagrams are given by the host, laid out by Graphviz ([`dots`] gives it the DOT of each
//! view, its nodes linking to their pages); without them, a page holds the DOT and draws it in
//! the browser with Graphviz for the browser, when the host says where to load it from.

use std::collections::{BTreeMap, HashMap};

use serde_json::{Value, json};

use crate::api;
use crate::navigation;
use crate::project::Compilation;
use crate::render::icons::icon;
use crate::source::SourceFile;

/// What the host gives to build the site.
pub struct Options<'a> {
    /// The name of the project, the title of the site.
    pub name: &'a str,
    /// The SVG of each view, by name, laid out by Graphviz and with its icons.
    pub svgs: &'a HashMap<String, String>,
    /// The elements of each view to move by hand, by name ([`crate::cytoscape`]), laid out like
    /// its SVG: its page offers to drag its nodes and bend its edges.
    pub elements: &'a HashMap<String, String>,
    /// Where a page loads Graphviz for the browser to draw a view that has no SVG (a path
    /// relative to the root of the site, or a URL); `None`: such a view shows its DOT.
    pub viz: Option<&'a str>,
    /// Whether the playground is beside the site, in `playground/`: the pages link to it.
    pub playground: bool,
    /// The language of the pages (their words; the contents are those of the project).
    pub language: crate::i18n::Language,
}

/// A file of the site: its path from the root of the site, its content.
pub struct File {
    pub path: String,
    pub content: String,
}

/// The DOT of each view, its nodes and frames linking to their pages: what the host lays out.
pub fn dots(compilation: &Compilation) -> Vec<(String, String)> {
    if compilation.has_errors() {
        return Vec::new();
    }
    compilation
        .plans
        .views
        .iter()
        .map(|view| {
            let mut diagnostics = Vec::new();
            let graph = compilation.evaluate(view, &mut diagnostics);
            let scene =
                crate::render::Scene::new(&graph, &compilation.plans, &compilation.registry, &compilation.model)
                    .with_language(compilation.language)
                    .with_page_links("../resources/")
                    .with_link_pages("../links/", Some(""));
            (view.name.clone(), crate::render::dot(&scene))
        })
        .collect()
}

/// The DOT of the neighbourhood of each resource exchanging with others, by qualified name:
/// itself, in bold, the resources at the other ends of its links, and those links, drawn in the
/// direction of the data (`arrows: data, placement: data`), each node leading to its page and each edge of a
/// link to the page of its link. One view of every link is evaluated, then cut around each.
pub fn neighbourhoods(compilation: &Compilation) -> HashMap<String, String> {
    use crate::plan::{EdgeSelector, Name, Render, Select, Selector, View};
    use crate::registry::{Attribute, Value as Literal, ValueKind};
    let (registry, model) = (&compilation.registry, &compilation.model);
    if compilation.has_errors() {
        return HashMap::new();
    }
    let span = crate::source::Span { file: crate::source::FileId(0), start: 0, end: 0, line: 0, column: 0 };
    let name = |text: &str| Name { text: text.to_owned(), span };
    let (mut kinds, mut layers) = (std::collections::BTreeSet::new(), std::collections::BTreeSet::new());
    for (index, link) in registry.links.iter().enumerate() {
        if let Some((source, target)) = model.link_ends.get(index).copied().flatten() {
            kinds.insert(registry.resource(source).kind.clone());
            kinds.insert(registry.resource(target).kind.clone());
            layers.extend(link.layers.iter().map(|(l, _)| l.clone()));
        }
    }
    if layers.is_empty() {
        return HashMap::new();
    }
    let option = |key: &str, value: &str| Attribute {
        key: key.to_owned(),
        key_span: span,
        value: Literal { kind: ValueKind::Identifier, raw: value.to_owned(), span },
    };
    let view = View {
        name: "neighbourhood".to_owned(),
        span,
        select: Some(Select {
            kinds: kinds.iter().map(|k| name(k)).collect(),
            filter: None,
            with_ends: false,
            without_isolated: true,
            group_by: Vec::new(),
            span,
        }),
        edges: vec![EdgeSelector {
            selector: Selector::Layers(layers.iter().map(|l| name(l)).collect()),
            filter: None,
            span,
        }],
        through_show: false,
        edge_options: Vec::new(),
        style: Vec::new(),
        render: Some(Render {
            formats: vec![name("svg")],
            options: vec![option("arrows", "data"), option("placement", "data"), option("direction", "lr")],
            span,
        }),
        zones: Vec::new(),
        attributes: Vec::new(),
    };
    let graph = crate::view::evaluate(&view, registry, model, &mut Vec::new());
    let mut around: HashMap<crate::registry::ResourceId, Vec<usize>> = HashMap::new();
    for (index, edge) in graph.edges.iter().enumerate() {
        around.entry(edge.source).or_default().push(index);
        if edge.target != edge.source {
            around.entry(edge.target).or_default().push(index);
        }
    }
    let mut out = HashMap::new();
    for (&id, edges) in &around {
        let edges: Vec<crate::view::GraphEdge> = edges.iter().map(|&e| graph.edges[e].clone()).collect();
        let ends: std::collections::BTreeSet<crate::registry::ResourceId> =
            edges.iter().flat_map(|e| [e.source, e.target]).collect();
        let cut = crate::view::Graph {
            nodes: graph.nodes.iter().copied().filter(|n| ends.contains(n)).collect(),
            edges,
            groups: Vec::new(),
            node_group: HashMap::new(),
            ..graph.clone()
        };
        let scene = crate::render::Scene::new(&cut, &compilation.plans, registry, model)
            .with_language(compilation.language)
            .with_page_links("../resources/")
            .with_link_pages("../links/", None);
        let mut dot = crate::render::dot(&scene);
        // The resource of the page in bold.
        if let Some(end) = dot.rfind('}') {
            dot.insert_str(end, &format!("  {} [penwidth=2.5];\n", crate::render::node_id(id)));
        }
        out.insert(registry.qualified_name(id), dot);
    }
    out
}

/// Builds the site.
pub fn build(compilation: &Compilation, files: &[SourceFile], options: &Options) -> Vec<File> {
    let links = match api::links(compilation, files) {
        Value::Array(links) => links,
        _ => Vec::new(),
    };
    let neighbourhoods = if options.viz.is_some() { neighbourhoods(compilation) } else { HashMap::new() };
    let site = Site {
        compilation,
        files,
        options,
        project: api::project(compilation, files, options.name),
        links,
        neighbourhoods,
    };
    site.build()
}

/// The page before the sites of the audiences of a project, each in the folder of its name
/// (`applications/`): a card per audience leading to its site, and the same list for a client
/// (`audiences.json`). The page lists every audience, to whoever opens it: what is behind each is
/// kept by the server that serves the folders. A card is grayed when its site does not answer the
/// reader (the page asks for `<name>/api/audience.json`): a convenience, not the protection.
pub fn landing(name: &str, audiences: &[&crate::audience::Publication], language: crate::i18n::Language) -> Vec<File> {
    let t = |english: &'static str| language.text(english);
    let mut cards = String::new();
    let mut list = Vec::new();
    for publication in audiences {
        let audience = &publication.audience;
        let folder = file_name(&audience.name);
        let mut holds = match &publication.kinds {
            None => t("The whole project.").to_owned(),
            Some(kinds) => {
                format!(
                    "{} {}",
                    t("A part of the project:"),
                    esc(&kinds.iter().cloned().collect::<Vec<_>>().join(", "))
                )
            }
        };
        if !publication.hide.is_empty() {
            let keys = publication.hide.iter().cloned().collect::<Vec<_>>().join(", ");
            holds.push_str(&format!(" {} {}", t("Without the keys:"), esc(&keys)));
        }
        cards.push_str(&format!(
            "<a class=\"card audience\" href=\"{folder}/index.html\" data-audience=\"{folder}\"><h3>{}</h3><p>{}</p><p class=\"muted\">{holds}</p><p class=\"muted denied\" hidden>{}</p></a>\n",
            esc(audience.title()),
            esc(audience.description.as_deref().unwrap_or_default()),
            t("You do not have access to it.")
        ));
        let mut record = publication.record();
        record["_links"] = json!({
            "site": { "href": format!("{folder}/index.html"), "type": "text/html" },
            "api": { "href": format!("{folder}/api/index.json") },
            "audience": { "href": format!("{folder}/api/audience.json") },
        });
        list.push(record);
    }
    let page = format!(
        "<!doctype html>\n<html lang=\"{lang}\">\n<head>\n<meta charset=\"utf-8\">\n<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n\
         <title>{name}</title>\n<link rel=\"stylesheet\" href=\"site.css\">\n</head>\n\
         <body>\n<header>\n<a class=\"brand\" href=\"index.html\">{name}</a>\n</header>\n<main>\n<h1>{name}</h1>\n<p class=\"lead\">{lead}</p>\n\
         <div class=\"cards\">\n{cards}</div>\n</main>\n\
         <footer>{generated} <a href=\"https://github.com/Jbbouille/cadastre\">Cadastre</a> {version} · <a href=\"audiences.json\">JSON</a></footer>\n\
         <script>\n{script}</script>\n</body>\n</html>\n",
        lang = language.code(),
        name = esc(name),
        lead = t(
            "This map is published for several audiences, each with its own readers. Open the one you have access to."
        ),
        generated = t("Generated by"),
        version = env!("CARGO_PKG_VERSION"),
        script = LANDING_JS,
    );
    let index = json!({
        "format": "cadastre-audiences",
        "version": api::VERSION,
        "cadastre": env!("CARGO_PKG_VERSION"),
        "name": name,
        "audiences": list,
        "_links": { "self": { "href": "audiences.json" }, "page": { "href": "index.html", "type": "text/html" } },
    });
    vec![
        File { path: "index.html".into(), content: page },
        File { path: "audiences.json".into(), content: pretty(&index) },
        File { path: "site.css".into(), content: CSS.to_owned() },
    ]
}

/// The page before the sites: a site that does not answer the reader with its JSON (refused, or
/// answered by a sign-in page) is grayed.
const LANDING_JS: &str = r#"for (const card of document.querySelectorAll("a.audience")) {
  fetch(card.dataset.audience + "/api/audience.json", { credentials: "same-origin" })
    .then((response) => response.ok && (response.headers.get("content-type") || "").includes("json"))
    .catch(() => false)
    .then((open) => {
      if (open) return;
      card.classList.add("closed");
      card.querySelector(".denied").hidden = false;
    });
}
"#;

struct Site<'a> {
    compilation: &'a Compilation,
    files: &'a [SourceFile],
    options: &'a Options<'a>,
    project: Value,
    /// The records of the links (`api/links.json`), each with its identifier.
    links: Vec<Value>,
    /// The DOT of the neighbourhood of each resource exchanging with others.
    neighbourhoods: HashMap<String, String>,
}

/// A folder of views, for the home page and the panel beside the views: the `group` of a view
/// (`"Network/Security"`), otherwise the folder and the file it is written in
/// (`network/security.cav`), less what all of them share: one file of views, no folder.
struct Folder<'v> {
    name: String,
    /// Its section on the home page: `views-network-security`.
    id: String,
    views: Vec<&'v Value>,
    folders: Vec<Folder<'v>>,
}

impl<'v> Folder<'v> {
    fn of(views: &'v [Value]) -> Self {
        let paths: Vec<Vec<String>> = views
            .iter()
            .map(|view| match view["group"].as_str() {
                Some(group) => group.split('/').map(str::trim).filter(|s| !s.is_empty()).map(str::to_owned).collect(),
                None => {
                    // `path:line:column`: the path alone, its file without its extension.
                    let declared = text(&view["declared"]);
                    let file = declared.rsplitn(3, ':').last().unwrap_or(declared.as_str()).replace('\\', "/");
                    let mut parts: Vec<String> = file.split('/').filter(|s| !s.is_empty()).map(str::to_owned).collect();
                    if let Some(last) = parts.last_mut()
                        && let Some(stem) = std::path::Path::new(last.as_str()).file_stem().and_then(|s| s.to_str())
                    {
                        *last = stem.to_owned();
                    }
                    parts
                }
            })
            .collect();
        let mut shared = paths.first().cloned().unwrap_or_default();
        for path in &paths {
            let same = shared.iter().zip(path).take_while(|(a, b)| a == b).count();
            shared.truncate(same);
        }
        let mut root = Folder { name: String::new(), id: "views".to_owned(), views: Vec::new(), folders: Vec::new() };
        for (view, path) in views.iter().zip(&paths) {
            let mut folder = &mut root;
            for part in &path[shared.len()..] {
                let at = match folder.folders.iter().position(|f| f.name == *part) {
                    Some(at) => at,
                    None => {
                        let id = format!("{}-{}", folder.id, file_name(part));
                        folder.folders.push(Folder { name: part.clone(), id, views: Vec::new(), folders: Vec::new() });
                        folder.folders.len() - 1
                    }
                };
                folder = &mut folder.folders[at];
            }
            folder.views.push(view);
        }
        for folder in &mut root.folders {
            folder.merge();
        }
        root
    }

    /// A folder holding a single folder and no view is one with it: `network › security`.
    fn merge(&mut self) {
        while self.views.is_empty() && self.folders.len() == 1 {
            let only = self.folders.pop().expect("one folder");
            self.name = format!("{} › {}", self.name, only.name);
            self.id = only.id;
            self.views = only.views;
            self.folders = only.folders;
        }
        for folder in &mut self.folders {
            folder.merge();
        }
    }

    fn count(&self) -> usize {
        self.views.len() + self.folders.iter().map(Folder::count).sum::<usize>()
    }

    /// The folders down to the view `name`, from the first under the root.
    fn path_to(&self, name: &str) -> Option<Vec<&Folder<'v>>> {
        if self.views.iter().any(|v| v["name"] == name) {
            return Some(Vec::new());
        }
        self.folders.iter().find_map(|f| {
            f.path_to(name).map(|mut path| {
                path.insert(0, f);
                path
            })
        })
    }
}

/// A diagram shrunk to a thumbnail until it no longer reads (a thread, or specks): its top left
/// corner instead, at a size that reads, as wide as the card at least; `None` when it reads whole.
fn crop(svg: &str) -> Option<f64> {
    let (width, height) = svg_size(svg)?;
    // The box of a thumbnail, in points: about 14rem by 7.5rem.
    let (box_width, box_height) = (170.0, 84.0);
    let fit = (box_width / width).min(box_height / height);
    if fit >= 0.4 {
        return None;
    }
    let cover = (box_width / width).max(box_height / height);
    // Its width in pixels (a point is 4/3 of a pixel).
    Some((width * cover.max(0.35) * 4.0 / 3.0).round())
}

/// The size of a drawing, in the unit of its `width` and `height` (points for Graphviz).
fn svg_size(svg: &str) -> Option<(f64, f64)> {
    let start = svg.find("<svg")?;
    let tag = &svg[start..start + svg[start..].find('>')?];
    let number = |key: &str| -> Option<f64> {
        let at = tag.find(&format!(" {key}=\""))? + key.len() + 3;
        let value = &tag[at..at + tag[at..].find('"')?];
        value.trim_end_matches(|c: char| c.is_ascii_alphabetic()).parse().ok().filter(|n: &f64| *n > 0.0)
    };
    Some((number("width")?, number("height")?))
}

/// The file name of a resource page or record: its qualified name, safe as a file name.
pub fn file_name(id: &str) -> String {
    id.chars().map(|c| if c.is_ascii_alphanumeric() || c == '.' || c == '-' || c == '_' { c } else { '_' }).collect()
}

fn esc(text: &str) -> String {
    text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

fn text(value: &Value) -> String {
    match value {
        Value::String(s) => s.clone(),
        Value::Null => String::new(),
        other => other.to_string(),
    }
}

fn strings(value: &Value) -> Vec<String> {
    value.as_array().map(|a| a.iter().map(text).collect()).unwrap_or_default()
}

fn kind_icon(kind: &str) -> String {
    match icon(kind) {
        Some(paths) => format!(
            "<svg class=\"icon\" viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"2\" \
             stroke-linecap=\"round\" stroke-linejoin=\"round\" aria-hidden=\"true\">{paths}</svg>"
        ),
        None => String::new(),
    }
}

impl Site<'_> {
    fn build(&self) -> Vec<File> {
        let mut out = Vec::new();
        out.push(File { path: "site.css".into(), content: CSS.to_owned() });
        out.push(File { path: "site.js".into(), content: JS.to_owned() });
        out.push(File { path: "zoom.js".into(), content: ZOOM.to_owned() });
        if !self.options.elements.is_empty() {
            out.push(File { path: "movable.js".into(), content: MOVABLE.to_owned() });
        }
        // The API: the records every page is built from, each written with its links
        // (`_links`) to the records it names; `api/index.json` is where to start.
        let records: Vec<Value> =
            self.compilation.ids().map(|id| api::resource(self.compilation, self.files, id)).collect();
        // The short records of the lists with what a filter reads (`parent`, `attributes`,
        // `references`): the servers on debian12 are found in one file, not in one per server.
        let summaries: Vec<Value> = match api::index(self.compilation, self.files) {
            Value::Array(list) => list
                .into_iter()
                .zip(&records)
                .map(|(mut summary, record)| {
                    if let Value::Object(map) = &mut summary {
                        for key in api::FILTERED {
                            map.insert((*key).to_owned(), record[*key].clone());
                        }
                    }
                    summary
                })
                .collect(),
            _ => Vec::new(),
        };
        let linked = |mut record: Value, add: &dyn Fn(&mut Value)| {
            add(&mut record);
            record
        };
        out.push(File {
            path: "api/index.json".into(),
            content: pretty(&navigation::index(self.compilation, self.options.name, self.options.playground)),
        });
        // How to read the API, for an agent given the address of the site.
        out.push(File { path: "api/AGENTS.md".into(), content: AGENTS.to_owned() });
        let mut project = self.project.clone();
        if let Value::Object(map) = &mut project {
            map.insert(
                "_links".into(),
                json!({ "self": { "href": "project.json" }, "index": { "href": "index.json" } }),
            );
        }
        out.push(File { path: "api/project.json".into(), content: pretty(&project) });
        // The audience the site is published for: what it holds, for a client and for a reader.
        if let Some(publication) = self.compilation.audience() {
            let mut audience = publication.record();
            if let Value::Object(map) = &mut audience {
                map.insert(
                    "_links".into(),
                    json!({
                        "self": { "href": "audience.json" },
                        "index": { "href": "index.json" },
                        "page": { "href": "../audience.html", "type": "text/html" },
                    }),
                );
            }
            out.push(File { path: "api/audience.json".into(), content: pretty(&audience) });
            out.push(File { path: "audience.html".into(), content: self.audience_page(publication) });
        }
        out.push(File { path: "api/schema.json".into(), content: pretty(&navigation::schema(self.compilation)) });
        let (kinds, kind_files) = navigation::kinds(self.compilation, &summaries);
        out.push(File { path: "api/kinds.json".into(), content: pretty(&kinds) });
        for (kind, file) in kind_files {
            out.push(File { path: format!("api/kinds/{}.json", file_name(&kind)), content: pretty(&file) });
        }
        let resources: Vec<Value> =
            summaries.iter().map(|s| linked(s.clone(), &|r| navigation::summary(r, navigation::Hrefs::ROOT))).collect();
        out.push(File { path: "api/resources.json".into(), content: pretty(&Value::Array(resources)) });
        let links: Vec<Value> =
            self.links.iter().map(|l| linked(l.clone(), &|r| navigation::link(r, navigation::Hrefs::ROOT))).collect();
        out.push(File { path: "api/links.json".into(), content: pretty(&Value::Array(links)) });
        for link in &self.links {
            if let Some(id) = link["id"].as_str() {
                out.push(File {
                    path: format!("api/links/{}.json", file_name(id)),
                    content: pretty(&linked(link.clone(), &|r| navigation::link(r, navigation::Hrefs::FOLDER))),
                });
            }
        }
        out.push(File {
            path: "api/views.json".into(),
            content: pretty(&navigation::views(self.compilation, self.files)),
        });
        out.push(File { path: "api/checks.json".into(), content: pretty(&api::checks(self.compilation, self.files)) });
        out.push(File { path: "api/search.json".into(), content: pretty(&api::search(self.compilation)) });
        for record in &records {
            out.push(File {
                path: format!("api/resources/{}.json", file_name(&text(&record["id"]))),
                content: pretty(&linked(record.clone(), &navigation::resource)),
            });
        }
        let mut views = Vec::new();
        for view in &self.compilation.plans.views {
            if let Ok(record) = api::view(self.compilation, self.files, view) {
                out.push(File {
                    path: format!("api/views/{}.json", file_name(&view.name)),
                    content: pretty(&linked(record.clone(), &navigation::view)),
                });
                views.push(record);
            }
        }
        // The diagrams as files: the thumbnails of the home page load them lazily.
        for (name, svg) in self.options.svgs {
            out.push(File { path: format!("views/{}.svg", file_name(name)), content: svg.clone() });
        }
        for (name, elements) in self.options.elements {
            out.push(File { path: format!("views/{}.elements.json", file_name(name)), content: elements.clone() });
        }
        // The own renderings of the views drawn as a sequence, a traversal or racks.
        let own = self.own_renderings();
        for (name, (format, content)) in &own {
            if format == "traversal" || format == "racks" {
                out.push(File { path: format!("views/{}.{format}.svg", file_name(name)), content: content.clone() });
            }
        }
        // The views each resource appears in.
        let mut appears: BTreeMap<String, Vec<(String, String)>> = BTreeMap::new();
        for view in &views {
            let name = text(&view["name"]);
            let title = text(&view["title"]);
            for node in view["nodes"].as_array().into_iter().flatten() {
                appears.entry(text(&node["id"])).or_default().push((name.clone(), title.clone()));
            }
            for frame in view["frames"].as_array().into_iter().flatten() {
                if let Some(id) = frame["resource"].as_str() {
                    appears.entry(id.to_owned()).or_default().push((name.clone(), title.clone()));
                }
            }
        }
        for list in appears.values_mut() {
            list.sort();
            list.dedup();
        }
        // The pages; the home page and the pages of the views with the panel of the views.
        let tree = Folder::of(&views);
        out.push(File { path: "index.html".into(), content: self.home(&tree, &records) });
        out.push(File { path: "browse.html".into(), content: self.browse(&records) });
        out.push(File { path: "checks.html".into(), content: self.checks() });
        out.push(File { path: "api.html".into(), content: self.api_page(&views, &records) });
        for view in &views {
            out.push(File {
                path: format!("views/{}.html", file_name(&text(&view["name"]))),
                content: self.view_page(view, own.get(&text(&view["name"])), &tree),
            });
        }
        // The pages of the links: the views drawing each (to its edge), the steps taking it.
        let mut drawn: BTreeMap<String, Vec<(String, String, usize)>> = BTreeMap::new();
        for view in &views {
            for (index, edge) in view["edges"].as_array().into_iter().flatten().enumerate() {
                for id in strings(&edge["links"]) {
                    drawn.entry(id).or_default().push((text(&view["name"]), text(&view["title"]), index));
                }
            }
        }
        let ids = self.compilation.model.link_ids(&self.compilation.registry);
        let mut steps: BTreeMap<String, Vec<(String, usize)>> = BTreeMap::new();
        for (process, events) in &self.compilation.model.processes {
            for (number, step) in events.iter().filter_map(|e| e.step()).enumerate() {
                for &link in &step.links {
                    if let Some(Some(id)) = ids.get(link) {
                        let process = self.compilation.registry.qualified_name(*process);
                        steps.entry(id.clone()).or_default().push((process, number + 1));
                    }
                }
            }
        }
        for list in steps.values_mut() {
            list.sort();
            list.dedup();
        }
        out.push(File { path: "links.html".into(), content: self.links_page() });
        for link in &self.links {
            let id = text(&link["id"]);
            out.push(File {
                path: format!("links/{}.html", file_name(&id)),
                content: self.link_page(
                    link,
                    drawn.get(&id).map(Vec::as_slice).unwrap_or_default(),
                    steps.get(&id).map(Vec::as_slice).unwrap_or_default(),
                ),
            });
        }
        for record in &records {
            let id = text(&record["id"]);
            let views_of = appears.get(&id).cloned().unwrap_or_default();
            out.push(File {
                path: format!("resources/{}.html", file_name(&id)),
                content: self.resource_page(record, &records, &views_of),
            });
        }
        out
    }

    /// A word of the pages in their language.
    fn t(&self, english: &'static str) -> &'static str {
        self.options.language.text(english)
    }

    /// The views whose `render` is a sequence diagram, a traversal or racks, with that rendering:
    /// the sequence as Mermaid text, the others as SVG. The first of them when a view has several.
    fn own_renderings(&self) -> BTreeMap<String, (String, String)> {
        let mut out = BTreeMap::new();
        if self.compilation.has_errors() {
            return out;
        }
        for view in &self.compilation.plans.views {
            let formats: Vec<String> =
                view.render.iter().flat_map(|r| r.formats.iter().map(|f| f.text.clone())).collect();
            let Some(format) = ["sequence", "traversal", "racks"].into_iter().find(|f| formats.iter().any(|w| w == f))
            else {
                continue;
            };
            // Drawn here rather than by `build`: the participants link to the pages of the site.
            let c = self.compilation;
            let mut diagnostics = Vec::new();
            let graph = c.evaluate(view, &mut diagnostics);
            let scene = crate::render::Scene::new(&graph, &c.plans, &c.registry, &c.model)
                .with_language(c.language)
                .with_page_links("../resources/");
            let content = match format {
                "sequence" => crate::render::sequence::sequence(&scene),
                "racks" => crate::render::racks::racks(&scene).0,
                _ => crate::render::traversal::traversal(&scene),
            };
            out.insert(view.name.clone(), (format.to_owned(), content));
        }
        out
    }

    /// The frame of every page: head, header with the search, the body, the footer.
    fn page(&self, root: &str, title: &str, body: &str) -> String {
        self.framed(root, title, None, body)
    }

    /// A page with the panel of the views beside it (`side`).
    fn framed(&self, root: &str, title: &str, side: Option<&str>, body: &str) -> String {
        let name = esc(self.options.name);
        let (open, close) = match side {
            Some(side) => (format!("<div class=\"frame\">\n{side}"), "</div>\n"),
            None => (String::new(), ""),
        };
        let playground = if self.options.playground {
            format!(
                "<a href=\"{root}playground/impact.html\">{}</a><a href=\"{root}playground/\">{}</a>",
                self.t("Failures"),
                self.t("Playground")
            )
        } else {
            String::new()
        };
        let audience = match self.compilation.audience() {
            Some(publication) => format!(
                " · <a href=\"{root}audience.html\">{} {}</a>",
                self.t("Audience:"),
                esc(publication.audience.title())
            ),
            None => String::new(),
        };
        format!(
            "<!doctype html>\n<html lang=\"{lang}\">\n<head>\n<meta charset=\"utf-8\">\n<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n\
             <title>{title} · {name}</title>\n<link rel=\"stylesheet\" href=\"{root}site.css\">\n</head>\n\
             <body data-root=\"{root}\" data-playground=\"{has_playground}\" data-cannot-draw=\"{cannot_draw}\" data-no-graphviz=\"{no_graphviz}\">\n<header>\n<a class=\"brand\" href=\"{root}index.html\">{name}</a>\n\
             <nav><a href=\"{root}index.html\">{views}</a><a href=\"{root}browse.html\">{resources}</a><a href=\"{root}links.html\">{links}</a><a href=\"{root}checks.html\">{checks}</a><a href=\"{root}api.html\">{api}</a>{playground}</nav>\n\
             <div class=\"search\"><input id=\"search\" type=\"search\" placeholder=\"{search}\" autocomplete=\"off\" aria-label=\"{search_label}\"><ul id=\"results\" hidden></ul></div>\n\
             </header>\n{open}<main>\n{body}\n</main>\n{close}<footer>{generated} <a href=\"https://github.com/Jbbouille/cadastre\">Cadastre</a> {version} · <a href=\"{root}api/project.json\">{model}</a>{audience}</footer>\n\
             <script src=\"{root}zoom.js\"></script>\n<script src=\"{root}site.js\"></script>\n</body>\n</html>\n",
            lang = self.options.language.code(),
            title = esc(title),
            version = env!("CARGO_PKG_VERSION"),
            has_playground = self.options.playground,
            cannot_draw = esc(self.t("Cannot draw the diagram:")),
            no_graphviz = esc(self.t("Graphviz for the browser could not be loaded.")),
            views = self.t("Views"),
            resources = self.t("Resources"),
            links = self.t("Links"),
            checks = self.t("Checks"),
            api = self.t("API"),
            search = esc(self.t("Search a resource, a view, a link…")),
            search_label = esc(self.t("Search a resource")),
            generated = self.t("Generated by"),
            model = self.t("JSON model"),
        )
    }

    fn resource_link(&self, root: &str, id: &str) -> String {
        let registry = &self.compilation.registry;
        let label = registry
            .ids()
            .find(|&r| registry.qualified_name(r) == id)
            .and_then(|r| api::label(registry, r))
            .unwrap_or_else(|| id.rsplit('.').next().unwrap_or(id).to_owned());
        format!("<a href=\"{root}resources/{}.html\" title=\"{}\">{}</a>", file_name(id), esc(id), esc(&label))
    }

    fn home(&self, tree: &Folder, records: &[Value]) -> String {
        let project = &self.project;
        let mut body = format!("<h1>{}</h1>\n", esc(self.options.name));
        if let Some(publication) = self.compilation.audience() {
            let partial = if publication.partial() {
                format!(
                    " <span class=\"muted\">{}</span>",
                    self.t("A part of the project: what is absent here is not published.")
                )
            } else {
                String::new()
            };
            body.push_str(&format!(
                "<p class=\"audience\"><a href=\"audience.html\">{} {}</a>{partial}</p>\n",
                self.t("Audience:"),
                esc(publication.audience.title())
            ));
        }
        let kinds = project["kinds"].as_object().cloned().unwrap_or_default();
        // The sites by their hosting, when there are several kinds of them: a hundred stores and
        // two datacenters are not "102 sites" to a reader.
        let mut hostings: BTreeMap<String, u64> = BTreeMap::new();
        for r in records.iter().filter(|r| r["kind"] == "site") {
            *hostings.entry(text(&r["attributes"]["hosting"])).or_default() += 1;
        }
        let by_hosting = if hostings.len() > 1 {
            let mut parts: Vec<(&String, &u64)> = hostings.iter().filter(|(h, _)| !h.is_empty()).collect();
            parts.sort_by(|a, b| b.1.cmp(a.1).then(a.0.cmp(b.0)));
            let parts: Vec<String> = parts.iter().map(|(h, n)| format!("{n} {}", esc(h))).collect();
            format!(" <span class=\"muted\">({})</span>", parts.join(", "))
        } else {
            String::new()
        };
        // Each count leads to its resources.
        let counts: Vec<String> = ["site", "system", "app", "database", "server", "saas"]
            .iter()
            .filter_map(|k| {
                kinds.get(*k).and_then(Value::as_u64).map(|n| {
                    let detail = if *k == "site" { by_hosting.as_str() } else { "" };
                    format!("<li><a href=\"browse.html#{k}\"><b>{n}</b> {}</a>{detail}</li>", plural(k, n))
                })
            })
            .collect();
        let (resources, links) = (project["resources"].as_u64().unwrap_or(0), project["links"].as_u64().unwrap_or(0));
        body.push_str(&format!(
            "<ul class=\"counts\"><li><a href=\"browse.html\"><b>{resources}</b> {}</a></li><li><a href=\"links.html\"><b>{links}</b> {}</a></li>{}</ul>\n",
            self.options.language.plural("resource", resources),
            self.options.language.plural("link", links),
            counts.join("")
        ));
        // A check of severity `info` that fails is something to know, not a failure.
        let not_passed = |c: &&&Value| c["result"] == "failed" || c["result"] == "cannot be evaluated";
        let checks: Vec<&Value> = project["checks"].as_array().into_iter().flatten().collect();
        let failing = checks.iter().filter(not_passed).filter(|c| c["severity"] != "info").count();
        let to_know = checks.iter().filter(not_passed).filter(|c| c["severity"] == "info").count();
        if !checks.is_empty() {
            let status = if failing == 0 { "ok" } else { "ko" };
            let mut parts =
                vec![format!("{} {}", checks.len(), self.options.language.plural("check", checks.len() as u64))];
            if failing > 0 {
                parts.push(format!("{failing} {}", self.t("failing")));
            }
            if to_know > 0 {
                parts.push(format!("{to_know} {}", self.t("to know")));
            }
            body.push_str(&format!(
                "<p class=\"checks {status}\"><a href=\"checks.html\">{}</a></p>\n",
                parts.join(" · ")
            ));
        }
        // The errors of the project: a failing check is a rule broken, not a map that cannot be drawn.
        let errors = self.compilation.errors().count();
        if errors > 0 {
            body.push_str(&format!(
                "<p class=\"checks ko\">{}</p>\n",
                self.t("The project has {n} error(s): the views are not drawn until they are fixed (see <a href=\"checks.html\">Checks</a>).")
                    .replace("{n}", &errors.to_string())
            ));
        }
        // The views in their folders, as cards or as a list (remembered by the browser).
        body.push_str(&format!("<h2 id=\"views\">{}", self.t("Views")));
        if tree.count() > 0 {
            body.push_str(&format!(
                " <span class=\"shape\" role=\"group\" aria-label=\"{}\"><button type=\"button\" data-shape=\"cards\" aria-pressed=\"true\">{}</button><button type=\"button\" data-shape=\"list\" aria-pressed=\"false\">{}</button></span>",
                esc(self.t("Show the views as")),
                self.t("Thumbnails"),
                self.t("List")
            ));
        }
        if self.options.playground {
            body.push_str(&format!(
                " <a class=\"new-view\" href=\"playground/compose.html#new\">{}</a>",
                self.t("+ New view")
            ));
        }
        body.push_str("</h2>\n<div class=\"views\">\n");
        self.folder_cards(&mut body, tree, 0);
        body.push_str("</div>\n");
        // The systems and the sites, the two entries of a map, compact: not by the files they are
        // written in (a file per app, a heading per system), the sites by their hosting, a hundred
        // stores folded under their count, the datacenters in sight.
        let systems: Vec<&Value> = records.iter().filter(|r| r["kind"] == "system" && r["parent"].is_null()).collect();
        if !systems.is_empty() {
            body.push_str(&format!(
                "<h2>{} <span class=\"count\">{}</span></h2>\n{}",
                self.t("Systems"),
                systems.len(),
                self.grid("system", &systems)
            ));
        }
        let sites: Vec<&Value> = records.iter().filter(|r| r["kind"] == "site" && r["parent"].is_null()).collect();
        if !sites.is_empty() {
            body.push_str(&format!("<h2>{} <span class=\"count\">{}</span></h2>\n", self.t("Sites"), sites.len()));
            let mut by_hosting: Vec<(String, Vec<&Value>)> = Vec::new();
            for site in sites {
                let hosting = text(&site["attributes"]["hosting"]);
                match by_hosting.iter_mut().find(|(h, _)| *h == hosting) {
                    Some((_, list)) => list.push(site),
                    None => by_hosting.push((hosting, vec![site])),
                }
            }
            // The fewest first: two datacenters before a hundred stores.
            by_hosting.sort_by_key(|(_, list)| list.len());
            const FOLDED_BEYOND: usize = 12;
            for (hosting, list) in &by_hosting {
                let grid = self.grid("site", list);
                if by_hosting.len() == 1 && list.len() <= FOLDED_BEYOND {
                    body.push_str(&grid);
                    continue;
                }
                let shown = match (hosting.is_empty(), by_hosting.len()) {
                    (_, 1) => self.options.language.plural("site", list.len() as u64).to_owned(),
                    (true, _) => self.t("hosting not stated").to_owned(),
                    (false, _) => esc(hosting),
                };
                body.push_str(&format!(
                    "<details class=\"hosting\"{}><summary>{shown} <span class=\"count\">{}</span></summary>\n{grid}</details>\n",
                    if list.len() <= FOLDED_BEYOND { " open" } else { "" },
                    list.len()
                ));
            }
        }
        let side = (tree.count() > 0).then(|| self.side("", tree, None));
        self.framed("", self.t("Home"), side.as_deref(), &body)
    }

    /// Resources in columns, each with its label and description.
    fn grid(&self, kind: &str, items: &[&Value]) -> String {
        let mut out = String::from("<ul class=\"grid\">\n");
        for r in items {
            let id = text(&r["id"]);
            let description = text(&r["description"]);
            out.push_str(&format!(
                "<li title=\"{}\">{}{} <span class=\"muted\">{}</span></li>\n",
                esc(&description),
                kind_icon(kind),
                self.resource_link("", &id),
                esc(&description)
            ));
        }
        out.push_str("</ul>\n");
        out
    }

    /// The views of a folder on the home page, as cards, then its folders, each folding.
    fn folder_cards(&self, out: &mut String, folder: &Folder, depth: usize) {
        if !folder.views.is_empty() {
            out.push_str("<div class=\"cards\">\n");
            for view in &folder.views {
                out.push_str(&self.card(view));
            }
            out.push_str("</div>\n");
        }
        let heading = if depth == 0 { "h3" } else { "h4" };
        for inner in &folder.folders {
            out.push_str(&format!(
                "<details class=\"folder\" id=\"{}\" open>\n<summary><{heading}>{}</{heading}> <span class=\"count\">{}</span></summary>\n",
                inner.id,
                esc(&inner.name),
                inner.count()
            ));
            self.folder_cards(out, inner, depth + 1);
            out.push_str("</details>\n");
        }
    }

    /// The card of a view: its diagram, title and description.
    fn card(&self, view: &Value) -> String {
        let name = text(&view["name"]);
        let thumb = match (self.options.svgs.get(&name), self.options.viz) {
            // The file of the diagram, loaded when the card comes into view: a light page.
            (Some(svg), _) => match crop(svg) {
                Some(width) => format!(
                    "<div class=\"thumb crop\"><img src=\"views/{}.svg\" alt=\"\" loading=\"lazy\" style=\"width: {width}px\"></div>",
                    file_name(&name)
                ),
                None => format!(
                    "<div class=\"thumb\"><img src=\"views/{}.svg\" alt=\"\" loading=\"lazy\"></div>",
                    file_name(&name)
                ),
            },
            (None, Some(viz)) => {
                let dot =
                    dots(self.compilation).into_iter().find(|(n, _)| *n == name).map(|(_, d)| d).unwrap_or_default();
                format!(
                    "<div class=\"thumb\" data-viz=\"{}\"><script type=\"text/vnd.graphviz\">{}</script></div>",
                    esc(viz),
                    dot.replace("</script", "<\\/script")
                )
            }
            (None, None) => format!("<div class=\"thumb empty\">{}</div>", self.t("no diagram")),
        };
        format!(
            "<a class=\"card\" href=\"views/{}.html\">{thumb}<h3>{}</h3><p>{}</p></a>\n",
            file_name(&name),
            esc(&text(&view["title"])),
            esc(&text(&view["description"]))
        )
    }

    /// The panel of the views, beside the home page and the pages of the views: their folders,
    /// the view shown highlighted and its folders open.
    fn side(&self, root: &str, tree: &Folder, current: Option<&str>) -> String {
        let total = tree.count();
        let mut out = format!(
            "<aside class=\"side\" aria-label=\"{views}\">\n<button class=\"side-toggle\" type=\"button\" aria-expanded=\"false\" title=\"{toggle}\"><span class=\"label\">{views}</span> <span class=\"count\">{total}</span></button>\n<nav class=\"tree\">\n",
            views = esc(self.t("Views")),
            toggle = esc(self.t("Show or hide the views")),
        );
        // A few views: every folder open; many: those of the view shown.
        self.side_list(&mut out, root, tree, current, total <= 30);
        out.push_str("</nav>\n</aside>\n");
        out
    }

    fn side_list(&self, out: &mut String, root: &str, folder: &Folder, current: Option<&str>, open: bool) {
        out.push_str("<ul>\n");
        for view in &folder.views {
            let name = text(&view["name"]);
            let here = if current == Some(name.as_str()) { " aria-current=\"page\"" } else { "" };
            let description = text(&view["description"]);
            let tip = if description.is_empty() { String::new() } else { format!(" title=\"{}\"", esc(&description)) };
            out.push_str(&format!(
                "<li><a href=\"{root}views/{}.html\"{here}{tip}>{}</a></li>\n",
                file_name(&name),
                esc(&text(&view["title"]))
            ));
        }
        for inner in &folder.folders {
            let unfolded = open || current.is_some_and(|c| inner.path_to(c).is_some());
            out.push_str(&format!(
                "<li><details{}><summary>{} <span class=\"count\">{}</span></summary>\n",
                if unfolded { " open" } else { "" },
                esc(&inner.name),
                inner.count()
            ));
            self.side_list(out, root, inner, current, open);
            out.push_str("</details></li>\n");
        }
        out.push_str("</ul>\n");
    }

    fn browse(&self, records: &[Value]) -> String {
        // The kinds within a resource (an interface, a component…) are on the page of what holds
        // them: noise in an index.
        let schema = &self.compilation.registry.schema;
        let within = |kind: &str| schema.kind_def(kind).is_some_and(|d| d.within);
        let mut by_kind: BTreeMap<String, Vec<&Value>> = BTreeMap::new();
        for r in records.iter().filter(|r| !within(&text(&r["kind"]))) {
            by_kind.entry(text(&r["kind"])).or_default().push(r);
        }
        let mut body = format!(
            "<h1>{}</h1>\n<p class=\"muted\">{}</p>\n",
            self.t("Resources"),
            self.t("Every resource of the registry, by kind; what is within another one (an interface, a component) is on its page.")
        );
        body.push_str("<p class=\"toc\">");
        for (kind, items) in &by_kind {
            body.push_str(&format!("<a href=\"#{kind}\">{kind} <span class=\"muted\">{}</span></a> ", items.len()));
        }
        body.push_str("</p>\n");
        // A filter of the rows, as they are typed; a kind of many resources folded under its count.
        body.push_str(&format!(
            "<p><input id=\"filter\" type=\"search\" placeholder=\"{}\" aria-label=\"{}\" autocomplete=\"off\"></p>\n",
            esc(self.t("Filter the resources: name, label, site…")),
            esc(self.t("Filter the resources"))
        ));
        const FOLDED_BEYOND: usize = 50;
        for (kind, items) in &by_kind {
            let open = items.len() <= FOLDED_BEYOND;
            body.push_str(&format!(
                "<details class=\"fold kind\" id=\"{kind}\" data-open=\"{open}\" data-count=\"{count}\"{}><summary><h2>{}{kind} <span class=\"count\">{count}</span></h2></summary>\n<table>\n<tr><th>{}</th><th>{}</th><th>{}</th><th>{}</th><th>{}</th></tr>\n",
                if open { " open" } else { "" },
                kind_icon(kind),
                self.t("Name"),
                self.t("Label"),
                self.t("Site"),
                self.t("System"),
                self.t("Owner"),
                count = items.len(),
            ));
            for r in items {
                body.push_str(&format!(
                    "<tr><td><a href=\"resources/{}.html\">{}</a>{}</td><td>{}</td><td>{}</td><td>{}</td><td>{}</td></tr>\n",
                    file_name(&text(&r["id"])),
                    esc(&text(&r["id"])),
                    if r["incomplete"] == true { format!(" <span class=\"tag\">{}</span>", self.t("incomplete")) } else { String::new() },
                    esc(&text(&r["label"])),
                    r["site"].as_str().map(|s| self.resource_link("", s)).unwrap_or_default(),
                    r["system"].as_str().map(|s| self.resource_link("", s)).unwrap_or_default(),
                    r["owner"].as_str().map(|s| self.resource_link("", s)).unwrap_or_default(),
                ));
            }
            body.push_str("</table>\n</details>\n");
        }
        self.page("", self.t("Resources"), &body)
    }

    fn checks(&self) -> String {
        let checks = &self.project["checks"];
        let mut body = format!(
            "<h1>{}</h1>\n<p class=\"muted\">{}</p>\n",
            self.t("Checks"),
            self.t("The rules of the project, run on its registry: its tests.")
        );
        let diagnostics: Vec<&Value> = self.project["diagnostics"].as_array().into_iter().flatten().collect();
        if checks.as_array().is_none_or(Vec::is_empty) {
            body.push_str(&format!("<p>{}</p>\n", self.t("No check in this project.")));
        }
        for check in checks.as_array().into_iter().flatten() {
            let result = text(&check["result"]);
            let info = check["severity"] == "info";
            let (status, shown) = match result.as_str() {
                "passed" => ("ok", self.t("passed")),
                "failed" if info => ("info", self.t("to know")),
                "failed" => ("ko", self.t("failed")),
                "cannot be evaluated" => ("ko", self.t("cannot be evaluated")),
                "nothing to run" => ("na", self.t("nothing to run")),
                _ => ("na", self.t("not run")),
            };
            body.push_str(&format!(
                "<section class=\"check {status}\">\n<h2>{} <span class=\"result\">{}</span></h2>\n",
                esc(&text(&check["name"])),
                esc(shown)
            ));
            if let Some(message) = check["message"].as_str() {
                body.push_str(&format!("<p>{}</p>\n", esc(message)));
            }
            let severity = match text(&check["severity"]).as_str() {
                "warning" => self.t("warning"),
                "info" => self.t("info"),
                _ => self.t("error"),
            };
            body.push_str(&format!(
                "<p class=\"muted\">{} · {} {severity} · {} {}</p>\n",
                esc(&text(&check["summary"])),
                self.t("severity"),
                self.t("declared at"),
                esc(&text(&check["declared"]))
            ));
            let failing = check["failing"].as_array().cloned().unwrap_or_default();
            if !failing.is_empty() {
                body.push_str("<ul>\n");
                for item in &failing {
                    body.push_str(&format!("<li>{}</li>\n", self.item_links("", &text(&item["item"]))));
                }
                body.push_str("</ul>\n");
            }
            body.push_str("</section>\n");
        }
        if !diagnostics.is_empty() {
            body.push_str(&format!(
                "<h2>{}</h2>\n<table>\n<tr><th>{}</th><th>{}</th><th>{}</th></tr>\n",
                self.t("Diagnostics"),
                self.t("Severity"),
                self.t("Message"),
                self.t("Where")
            ));
            for d in diagnostics {
                body.push_str(&format!(
                    "<tr class=\"{}\"><td>{}</td><td>{}{}</td><td>{}</td></tr>\n",
                    esc(&text(&d["severity"])),
                    match text(&d["severity"]).as_str() {
                        "warning" => self.t("warning"),
                        "info" => self.t("info"),
                        "incomplete" => self.t("incomplete"),
                        _ => self.t("error"),
                    },
                    esc(&text(&d["message"])),
                    d["help"].as_str().map(|h| format!(" <span class=\"muted\">{}</span>", esc(h))).unwrap_or_default(),
                    esc(&text(&d["at"]))
                ));
            }
            body.push_str("</table>\n");
        }
        self.page("", self.t("Checks"), &body)
    }

    /// The way of an edge, its steps separated by commas, the variants of a step by `or`:
    /// `sw-01 or sw-02, fw`.
    fn way(&self, root: &str, steps: &Value) -> String {
        steps
            .as_array()
            .into_iter()
            .flatten()
            .map(|step| {
                strings(step)
                    .iter()
                    .map(|c| self.resource_link(root, c))
                    .collect::<Vec<_>>()
                    .join(&format!(" {} ", self.t("or")))
            })
            .collect::<Vec<_>>()
            .join(", ")
    }

    /// The API: the JSON files of the site, what each holds, with a live example of each.
    fn api_page(&self, views: &[Value], records: &[Value]) -> String {
        let example_resource = records.first().map(|r| text(&r["id"]));
        let example_view = views.first().map(|v| text(&v["name"]));
        let example_kind = records.first().map(|r| text(&r["kind"]));
        let example_link = self.links.iter().find_map(|l| l["id"].as_str().map(str::to_owned));
        let mut body = format!(
            "<h1>API</h1>\n<p class=\"lead\">{}</p>\n",
            self.t("The model of the project as JSON files, static, beside these pages: for scripts, dashboards and agents. Read them with <code>fetch</code> from a page, <code>curl</code> from a script, or as files in the deployed folder. The model is read only: writing is editing the sources and going through Git.")
        );
        body.push_str(&format!(
            "<p class=\"muted\">{}</p>\n",
            self.t("Format <code>cadastre-model</code>, version <b>{version}</b>: within a version a field is added, never removed nor renamed. Every resource is designated by its qualified name (<code>{example}</code>).")
                .replace("{version}", &self.project["version"].to_string())
                .replace("{example}", &esc(example_resource.as_deref().unwrap_or("dc1.lan.apps.web01")))
        ));
        body.push_str(&format!(
            "<h2>{}</h2>\n<p>{}</p>\n",
            self.t("Navigating"),
            self.t("Start from <a href=\"api/index.json\">api/index.json</a> and follow the links: the records carry a block <code>_links</code> beside their fields, each <code>href</code> relative to the file it is in, leading to the records it names (a resource to its parent, its kind, its links, the resources of its references), so that no path is built by hand.")
        ));
        // A first script, on this project: the resources of a kind, filtered on one of their keys.
        let example = records.iter().find_map(|record| {
            let (key, value) = record["attributes"]
                .as_object()?
                .iter()
                .find(|(k, v)| v.is_string() && *k != "description" && *k != "label")?;
            Some((text(&record["kind"]), key.clone(), value.as_str()?.to_owned()))
        });
        if let Some((kind, key, value)) = example {
            let script = format!(
                "const response = await fetch(\"api/kinds/{kind}.json\");\nconst {{ resources }} = await response.json();\n// Each with its keys: no file per resource to read.\nconst found = resources.filter((r) => r.attributes[{key}] === {value});\nconsole.log(found.map((r) => r.id));",
                kind = file_name(&kind),
                key = serde_json::to_string(&key).unwrap_or_default(),
                value = serde_json::to_string(&value).unwrap_or_default(),
            );
            body.push_str(&format!(
                "<h2>{}</h2>\n<p>{}</p>\n<pre class=\"dot\">{}</pre>\n",
                self.t("A first script"),
                self.t("The lists carry the keys of each resource, so a filter reads one file. More in JavaScript, Python and jq: <a href=\"https://github.com/Jbbouille/cadastre/blob/master/docs/api.md#using-it\">docs/api.md</a>."),
                esc(&script)
            ));
        }
        body.push_str(&format!(
            "<h2>{}</h2>\n<table>\n<tr><th>{}</th><th>{}</th><th>{}</th></tr>\n",
            self.t("The files"),
            self.t("File"),
            self.t("What it holds"),
            self.t("Example")
        ));
        let mut row = |path: &str, what: &'static str, example: Option<String>| {
            let link = example.map(|e| format!("<a href=\"{e}\">{}</a>", esc(&e))).unwrap_or_default();
            body.push_str(&format!(
                "<tr><td><code>{}</code></td><td>{}</td><td>{link}</td></tr>\n",
                esc(path),
                self.t(what)
            ));
        };
        row(
            "api/index.json",
            "where to start: what the API holds, a link to each file, and the templates of the others (resources/{id}.json)",
            Some("api/index.json".to_owned()),
        );
        row(
            "api/AGENTS.md",
            "how to read this API, for an AI agent or a script: the rules, the files, the tasks, the network path between two resources",
            Some("api/AGENTS.md".to_owned()),
        );
        if self.compilation.audience().is_some() {
            row(
                "api/audience.json",
                "the audience this site is published for: its name, title, kinds, and whether it holds a part of the project only (partial)",
                Some("api/audience.json".to_owned()),
            );
        }
        row(
            "api/schema.json",
            "the schema of the project: each kind with its parents and keys (type, required, list, declared by the language or the project), the keys of every resource, of the links and of each layer, the groups of kinds",
            Some("api/schema.json".to_owned()),
        );
        row(
            "api/kinds.json",
            "every kind, with the kind it is like and its number of resources",
            Some("api/kinds.json".to_owned()),
        );
        row(
            "api/kinds/<kind>.json",
            "the resources of a kind, as short records",
            example_kind.map(|kind| format!("api/kinds/{}.json", file_name(&kind))),
        );
        row(
            "api/project.json",
            "the project: its name, counts by kind, views, checks and their results, modules, files, diagnostics",
            Some("api/project.json".to_owned()),
        );
        row(
            "api/resources.json",
            "every resource as its short record: id, kind, name, label, owner, operator, site, system, incomplete, missing, declared",
            Some("api/resources.json".to_owned()),
        );
        row(
            "api/resources/<id>.json",
            "the full record of a resource: the short record, then virtual, description, parent, path, module, attributes (every key written), references (each reference key resolved to qualified names), children, members, hosts (what runs on it), runs_here (what runs on what it contains), failures (the impact analysis), failure_pairs (the pairs of failures its redundancy rests on), questions, changed (date, author, commit of its last change, with `[history]`), outgoing and incoming links (with, name, port, layers, carries, through, through_steps, through_deduced, attributes, declared)",
            example_resource.map(|id| format!("api/resources/{}.json", file_name(&id))),
        );
        row(
            "api/links.json",
            "every link, both ends named: source, target, id, name, port, layers, carries, through, attributes, declared",
            Some("api/links.json".to_owned()),
        );
        row(
            "api/links/<id>.json",
            "a link, by its identifier: the record of links.json",
            example_link.map(|id| format!("api/links/{}.json", file_name(&id))),
        );
        row(
            "api/views.json",
            "every view as declared: name, title, description, group, formats, declared",
            Some("api/views.json".to_owned()),
        );
        row(
            "api/views/<name>.json",
            "a view evaluated: name, title, description, formats, declared, then nodes (id, kind, label, frame), frames (id, title, resource, in), edges (source, target, relation, ports, layers, carries, through, through_steps, step, links, exchange, reversed), diagnostics, and without_keys in the site of an audience (the keys taken out of its columns and labels); absent while the project has errors",
            example_view.map(|name| format!("api/views/{}.json", file_name(&name))),
        );
        row(
            "api/checks.json",
            "the checks and their results: name, severity, message, declared, result (passed, failed, cannot be evaluated, nothing to run, not run), summary, selected, failing (item, declared)",
            Some("api/checks.json".to_owned()),
        );
        row(
            "api/search.json",
            "the index of the search of these pages: id, kind, label, words",
            Some("api/search.json".to_owned()),
        );
        row("views/<name>.svg", "the diagram of a view, when laid out at build time", None);
        body.push_str("</table>\n");
        body.push_str(&format!(
            "<h2>{}</h2>\n<ul>\n<li><code>cadastre export json</code>: {}</li>\n<li><code>cadastre mcp</code>: {}</li>\n<li><code>cadastre serve</code>: {}</li>\n</ul>\n",
            self.t("The same model elsewhere"),
            self.t("the whole model in one file."),
            self.t("the same records for an agent, through the Model Context Protocol."),
            self.t("these paths computed at each request from the files on disk.")
        ));
        self.page("", self.t("API"), &body)
    }

    /// The page of the audience of the site: what is published here, and what is not.
    fn audience_page(&self, publication: &crate::audience::Publication) -> String {
        let audience = &publication.audience;
        let mut body = format!("<p class=\"crumbs\">{}</p>\n<h1>{}</h1>\n", self.t("Audience"), esc(audience.title()));
        if let Some(description) = &audience.description {
            body.push_str(&format!("<p class=\"lead\">{}</p>\n", esc(description)));
        }
        if !publication.partial() {
            body.push_str(&format!("<p>{}</p>\n", self.t("This site publishes the whole project.")));
        } else {
            body.push_str(&format!(
                "<p>{}</p>\n",
                self.t("This site publishes a part of the project. What is absent here is not published: it may well exist.")
            ));
            // What is left out, said in words: never a name of it.
            let mut left_out: Vec<String> = Vec::new();
            if let Some(kinds) = &publication.kinds {
                body.push_str(&format!(
                    "<h2>{}</h2>\n<p class=\"muted\">{}</p>\n<ul class=\"grid\">\n",
                    self.t("Published here"),
                    self.t("The resources of these kinds, the links between them, the views drawing nothing else and the checks on them.")
                ));
                let counts = self.project["kinds"].as_object().cloned().unwrap_or_default();
                for kind in kinds {
                    match counts.get(kind).and_then(Value::as_u64) {
                        Some(n) => body.push_str(&format!(
                            "<li>{}<a href=\"browse.html#{kind}\">{kind}</a> <span class=\"muted\">{n}</span></li>\n",
                            kind_icon(kind)
                        )),
                        None => body
                            .push_str(&format!("<li>{}{kind} <span class=\"muted\">0</span></li>\n", kind_icon(kind))),
                    }
                }
                body.push_str("</ul>\n");
                left_out.extend(
                    [
                        "The resources of the other kinds, and what is within them.",
                        "What names them: the key of a resource or of a link designating one of them (what an application runs on, the devices a flow goes through), and what the compiler deduces through them.",
                        "The views drawing one of them or written with its name, and the checks on them: a view is published whole or not at all.",
                    ]
                    .map(|text| self.t(text).to_owned()),
                );
            }
            if !publication.hide.is_empty() {
                let keys: Vec<String> =
                    publication.hide.iter().map(|key| format!("<code>{}</code>", esc(key))).collect();
                left_out.push(format!(
                    "{} {}",
                    self.t("These keys of the resources and of the links, wherever they are written: a view showing one in a column or a label is published without it, a view or a check filtering or grouping on one is not published:"),
                    keys.join(", ")
                ));
            }
            left_out.push(
                self.t("The diagnostics of the compiler, and the playground with the sources of the project.")
                    .to_owned(),
            );
            body.push_str(&format!("<h2>{}</h2>\n<ul>\n", self.t("Not published here")));
            for item in &left_out {
                body.push_str(&format!("<li>{item}</li>\n"));
            }
            body.push_str("</ul>\n");
        }
        body.push_str(&format!(
            "<p class=\"muted\"><a href=\"https://github.com/Jbbouille/cadastre/blob/master/docs/audiences.md\">{}</a> · <a href=\"api/audience.json\">JSON</a></p>\n",
            self.t("How a project is published for several audiences")
        ));
        self.page("", self.t("Audience"), &body)
    }

    /// A failing item of a check (`shop.front -> bank`, `shop.front`): its names linked.
    fn item_links(&self, root: &str, item: &str) -> String {
        let registry = &self.compilation.registry;
        item.split(' ')
            .map(|word| {
                if registry.ids().any(|r| registry.qualified_name(r) == word) {
                    format!("<a href=\"{root}resources/{}.html\">{}</a>", file_name(word), esc(word))
                } else {
                    esc(word)
                }
            })
            .collect::<Vec<_>>()
            .join(" ")
    }

    fn view_page(&self, view: &Value, own: Option<&(String, String)>, tree: &Folder) -> String {
        let root = "../";
        let name = text(&view["name"]);
        let mut crumbs = format!("<a href=\"{root}index.html#views\">{}</a> ›", self.t("Views"));
        for folder in tree.path_to(&name).unwrap_or_default() {
            crumbs.push_str(&format!(" <a href=\"{root}index.html#{}\">{}</a> ›", folder.id, esc(&folder.name)));
        }
        let mut body = format!("<p class=\"crumbs\">{crumbs}</p>\n<h1>{}</h1>\n", esc(&text(&view["title"])));
        if let Some(description) = view["description"].as_str() {
            body.push_str(&format!("<p class=\"lead\">{}</p>\n", esc(description)));
        }
        let mut actions = vec![format!("<a href=\"{root}api/views/{}.json\">JSON</a>", file_name(&name))];
        if self.options.playground {
            actions.push(format!(
                "<a href=\"{root}playground/#view={}\">{}</a>",
                esc(&name),
                self.t("Open in the playground")
            ));
            actions.push(format!(
                "<a href=\"{root}playground/compose.html#view={}\">{}</a>",
                esc(&name),
                self.t("Change it in the composer")
            ));
        }
        body.push_str(&format!("<p class=\"actions\">{}</p>\n", actions.join(" · ")));
        // A view drawn as a sequence diagram, a traversal or racks: that drawing first, the graph
        // after.
        match own {
            Some((format, content)) if format == "traversal" || format == "racks" => {
                body.push_str(&format!("<figure class=\"diagram\">{}</figure>\n", svg_body(content)));
            }
            Some((_, mermaid)) => {
                // The `link` lines of the participants become links on their boxes once drawn.
                let (links, text) = participant_links(mermaid);
                body.push_str(&format!(
                    "<figure class=\"diagram\" data-links=\"{}\"><pre class=\"mermaid\">{}</pre></figure>\n<script type=\"module\">{}</script>\n",
                    esc(&links.to_string()),
                    esc(&text),
                    MERMAID_SCRIPT.replace("{MERMAID_CDN}", MERMAID_CDN)
                ));
            }
            None => {}
        }
        if own.is_some() {
            body.push_str(&format!("<h2>{}</h2>\n", self.t("As a graph")));
        }
        match self.options.svgs.get(&name) {
            // With its elements: a button to move it by hand (site.js).
            Some(svg) if self.options.elements.contains_key(&name) => body.push_str(&format!(
                "<p class=\"actions\"><button class=\"move\" data-elements=\"{root}views/{}.elements.json\" \
                 data-back=\"{}\">{}</button> <span class=\"muted move-help\" hidden>{}</span></p>\n\
                 <figure class=\"diagram wide\">{}</figure>\n",
                file_name(&name),
                esc(self.t("Back to the diagram")),
                esc(self.t("Move by hand")),
                esc(self.t("Drag the nodes and the frames; right click on an edge to add or remove a bend.")),
                svg_body(svg)
            )),
            Some(svg) => body.push_str(&format!("<figure class=\"diagram wide\">{}</figure>\n", svg_body(svg))),
            None => {
                let dot =
                    dots(self.compilation).into_iter().find(|(n, _)| *n == name).map(|(_, d)| d).unwrap_or_default();
                match self.options.viz {
                    Some(viz) => body.push_str(&format!(
                        "<figure class=\"diagram wide\" data-viz=\"{}\"><script type=\"text/vnd.graphviz\">{}</script><p class=\"muted\">{}</p></figure>\n",
                        esc(viz),
                        dot.replace("</script", "<\\/script"),
                        self.t("Drawing…")
                    )),
                    None => body.push_str(&format!("<pre class=\"dot\">{}</pre>\n", esc(&dot))),
                }
            }
        }
        // Published for an audience that does not read some of the keys it shows.
        let without: Vec<String> =
            strings(&view["without_keys"]).iter().map(|key| format!("<code>{}</code>", esc(key))).collect();
        if !without.is_empty() {
            body.push_str(&format!(
                "<p class=\"muted\">{} {}</p>\n",
                self.t(
                    "Published without the keys this site does not publish, taken out of its columns or its labels:"
                ),
                without.join(", ")
            ));
        }
        for warning in view["diagnostics"].as_array().into_iter().flatten() {
            body.push_str(&format!("<p class=\"warning\">{}</p>\n", esc(&text(&warning["message"]))));
        }
        // The edges, in the direction of the drawing, each a click away from the drawing
        // (`#edge-3`); then the nodes, folded.
        let edges = view["edges"].as_array().cloned().unwrap_or_default();
        if !edges.is_empty() {
            body.push_str(&format!(
                "<h2>{} <span class=\"muted\">{}</span></h2>\n<table>\n<tr><th>{}</th><th>{}</th><th>{}</th><th title=\"{}\">{}</th><th>{}</th><th>{}</th><th>{}</th></tr>\n",
                self.t("Edges"),
                edges.len(),
                self.t("From"),
                self.t("To"),
                self.t("Links"),
                esc(self.t("Where the data go: → from the first column to the second, ← back (exchange)")),
                self.t("Data"),
                self.t("Layers"),
                self.t("Carries"),
                self.t("Through")
            ));
            for (index, e) in edges.iter().enumerate() {
                let reversed = e["reversed"] == true;
                let (from, to) = if reversed { (&e["target"], &e["source"]) } else { (&e["source"], &e["target"]) };
                let links: Vec<String> = strings(&e["links"])
                    .iter()
                    .filter_map(|id| self.link(id))
                    .map(|l| self.link_cell(root, l))
                    .collect();
                let links = if links.is_empty() {
                    esc(&e["relation"].as_str().map_or_else(|| strings(&e["ports"]).join(", "), str::to_owned))
                } else {
                    links.join(", ")
                };
                body.push_str(&format!(
                    "<tr id=\"edge-{index}\"><td>{}</td><td>{}</td><td>{links}</td><td>{}</td><td>{}</td><td>{}</td><td>{}</td></tr>\n",
                    self.resource_link(root, &text(from)),
                    self.resource_link(root, &text(to)),
                    data_along(&text(&e["exchange"]), reversed),
                    esc(&strings(&e["layers"]).join(", ")),
                    strings(&e["carries"]).iter().map(|c| self.resource_link(root, c)).collect::<Vec<_>>().join(", "),
                    self.way(root, &e["through_steps"]),
                ));
            }
            body.push_str("</table>\n");
        }
        let nodes = view["nodes"].as_array().cloned().unwrap_or_default();
        if !nodes.is_empty() {
            body.push_str(&format!(
                "<details class=\"fold\"><summary><h2>{} <span class=\"muted\">{}</span></h2></summary>\n<table>\n<tr><th>{}</th><th>{}</th><th>{}</th></tr>\n",
                self.t("Nodes"),
                nodes.len(),
                self.t("Resource"),
                self.t("Kind"),
                self.t("Frame")
            ));
            for node in &nodes {
                body.push_str(&format!(
                    "<tr><td>{}{}</td><td>{}</td><td>{}</td></tr>\n",
                    kind_icon(&text(&node["kind"])),
                    self.resource_link(root, &text(&node["id"])),
                    esc(&text(&node["kind"])),
                    esc(&frame_title(view, &node["frame"]))
                ));
            }
            body.push_str("</table>\n</details>\n");
        }
        let side = self.side(root, tree, Some(&name));
        self.framed(root, &text(&view["title"]), Some(&side), &body)
    }

    /// The record of a link (`api/links.json`) by its identifier.
    fn link(&self, id: &str) -> Option<&Value> {
        self.links.iter().find(|l| l["id"] == id)
    }

    /// A link in a table: its port (`link` without one) leading to its page, its name beside.
    fn link_cell(&self, root: &str, link: &Value) -> String {
        let port = link["port"].as_str().unwrap_or(self.t("link"));
        let shown = match link["name"].as_str() {
            Some(name) => format!("{} <span class=\"muted\">{}</span>", esc(port), esc(name)),
            None => esc(port),
        };
        match link["id"].as_str() {
            Some(id) => format!("<a href=\"{root}links/{}.html\">{shown}</a>", file_name(id)),
            None => shown,
        }
    }

    /// Where the data of a link go, seen from one of its ends (`source`: the end opening the
    /// connection): sends, receives, both ways; empty when its `exchange` is not written.
    fn data_seen_from(&self, exchange: &str, source: bool) -> String {
        let word = match (exchange, source) {
            ("push", true) | ("pull", false) => self.t("sends"),
            ("pull", true) | ("push", false) => self.t("receives"),
            ("both", _) => self.t("both ways"),
            _ => return String::new(),
        };
        format!("{word} <span class=\"muted\">({})</span>", esc(exchange))
    }

    /// The sentence of a link page saying where its data go and who opens the connection.
    fn data_sentence(&self, root: &str, link: &Value) -> String {
        let (source, target) =
            (self.resource_link(root, &text(&link["source"])), self.resource_link(root, &text(&link["target"])));
        let sentence = match text(&link["attributes"]["exchange"]).as_str() {
            "push" => self.t("{source} sends the data to {target} (push), opening the connection."),
            "pull" => self.t("{source} fetches the data from {target} (pull), opening the connection."),
            "both" => self.t("{source} and {target} exchange data both ways (both); {source} opens the connection."),
            _ => self.t(
                "{source} opens the connection to {target}; where the data go is not written (exchange: push, pull or both).",
            ),
        };
        sentence.replace("{source}", &source).replace("{target}", &target)
    }

    /// The page of a link: where its data go, its facts, the views drawing it, the steps of the
    /// processes taking it.
    fn link_page(&self, link: &Value, drawn: &[(String, String, usize)], steps: &[(String, usize)]) -> String {
        let root = "../";
        let (source, target) = (text(&link["source"]), text(&link["target"]));
        let label = |id: &str| {
            let registry = &self.compilation.registry;
            registry
                .ids()
                .find(|&r| registry.qualified_name(r) == id)
                .and_then(|r| api::label(registry, r))
                .unwrap_or_else(|| id.rsplit('.').next().unwrap_or(id).to_owned())
        };
        let title = format!("{} → {}", label(&source), label(&target));
        let mut body = format!(
            "<p class=\"crumbs\"><a href=\"{root}links.html\">{}</a> › {}</p>\n",
            self.t("Links"),
            self.resource_link(root, &source)
        );
        body.push_str(&format!(
            "<h1>{} <span class=\"kind\">{}{}</span></h1>\n<p class=\"muted mono\">{}</p>\n",
            esc(&title),
            self.t("link"),
            link["name"].as_str().map(|n| format!(" {}", esc(n))).unwrap_or_default(),
            esc(&text(&link["id"]))
        ));
        if let Some(description) = link["attributes"]["description"].as_str() {
            body.push_str(&format!("<p class=\"lead\">{}</p>\n", esc(description)));
        }
        body.push_str(&format!("<p class=\"lead data\">{}</p>\n", self.data_sentence(root, link)));
        let mut facts: Vec<(String, String)> = vec![
            (self.t("From").to_owned(), self.resource_link(root, &source)),
            (self.t("To").to_owned(), self.resource_link(root, &target)),
        ];
        if let Some(port) = link["port"].as_str() {
            facts.push((self.t("Port").to_owned(), esc(port)));
        }
        let layers = strings(&link["layers"]);
        if !layers.is_empty() {
            facts.push((self.t("Layers").to_owned(), esc(&layers.join(", "))));
        }
        let carries = strings(&link["carries"]);
        if !carries.is_empty() {
            facts.push((
                self.t("Carries").to_owned(),
                carries.iter().map(|c| self.resource_link(root, c)).collect::<Vec<_>>().join(", "),
            ));
        }
        let way = self.way(root, &link["through_steps"]);
        if !way.is_empty() {
            let deduced = if link["through_deduced"] == true {
                format!(" <span class=\"muted\">({})</span>", self.t("deduced"))
            } else {
                String::new()
            };
            facts.push((self.t("Through").to_owned(), format!("{way}{deduced}")));
        }
        if let Some(name) = link["name"].as_str() {
            facts.push((self.t("Name").to_owned(), esc(name)));
        }
        if let Some(attributes) = link["attributes"].as_object() {
            for (key, value) in attributes {
                if ["description", "carries", "through"].contains(&key.as_str()) {
                    continue;
                }
                facts.push((key.clone(), esc(&strings_or_text(value))));
            }
        }
        body.push_str("<dl class=\"facts\">\n");
        for (key, value) in &facts {
            body.push_str(&format!("<dt>{}</dt><dd>{value}</dd>\n", esc(key)));
        }
        body.push_str("</dl>\n");
        if !drawn.is_empty() {
            body.push_str(&format!("<h2>{}</h2>\n<ul class=\"list\">\n", self.t("Shown in")));
            for (name, title, edge) in drawn {
                body.push_str(&format!(
                    "<li><a href=\"{root}views/{}.html#edge-{edge}\">{}</a></li>\n",
                    file_name(name),
                    esc(title)
                ));
            }
            body.push_str("</ul>\n");
        }
        if !steps.is_empty() {
            body.push_str(&format!("<h2>{}</h2>\n<ul class=\"list\">\n", self.t("Steps of processes")));
            for (process, step) in steps {
                body.push_str(&format!(
                    "<li>{} <span class=\"muted\">{} {step}</span></li>\n",
                    self.resource_link(root, process),
                    self.t("step")
                ));
            }
            body.push_str("</ul>\n");
        }
        body.push_str(&format!(
            "<p class=\"muted\">{} <code>{}</code> · <a href=\"{root}api/links.json\">JSON</a></p>\n",
            self.t("Declared at"),
            esc(&text(&link["declared"]))
        ));
        self.page(root, &title, &body)
    }

    /// Every link: who opens the connection, where the data go.
    fn links_page(&self) -> String {
        let mut body = format!(
            "<h1>{}</h1>\n<p class=\"muted\">{}</p>\n",
            self.t("Links"),
            self.t("Every link of the registry, from the resource opening the connection; Data says where the data go: → along the link, ← back.")
        );
        let mut links: Vec<&Value> = self.links.iter().collect();
        links.sort_by_key(|l| (text(&l["source"]), text(&l["target"]), text(&l["port"])));
        body.push_str(&format!(
            "<table>\n<tr><th>{}</th><th>{}</th><th>{}</th><th>{}</th><th>{}</th><th>{}</th></tr>\n",
            self.t("From"),
            self.t("To"),
            self.t("Link"),
            self.t("Data"),
            self.t("Layers"),
            self.t("Carries")
        ));
        for l in links {
            body.push_str(&format!(
                "<tr><td>{}</td><td>{}</td><td>{}</td><td>{}</td><td>{}</td><td>{}</td></tr>\n",
                self.resource_link("", &text(&l["source"])),
                self.resource_link("", &text(&l["target"])),
                self.link_cell("", l),
                data_along(&text(&l["attributes"]["exchange"]), false),
                esc(&strings(&l["layers"]).join(", ")),
                strings(&l["carries"]).iter().map(|c| self.resource_link("", c)).collect::<Vec<_>>().join(", "),
            ));
        }
        body.push_str("</table>\n");
        self.page("", self.t("Links"), &body)
    }

    fn resource_page(&self, record: &Value, records: &[Value], views: &[(String, String)]) -> String {
        let root = "../";
        let id = text(&record["id"]);
        let kind = text(&record["kind"]);
        let label = record["label"].as_str().map(str::to_owned).unwrap_or_else(|| text(&record["name"]));
        let mut body = String::new();
        // Where it is: the resources of its kind, then the path from the root.
        let mut crumbs = vec![
            format!("<a href=\"{root}browse.html\">{}</a>", self.t("Resources")),
            format!("<a href=\"{root}browse.html#{}\">{}</a>", esc(&kind), esc(&kind)),
        ];
        crumbs.extend(strings(&record["path"]).iter().map(|p| self.resource_link(root, p)));
        body.push_str(&format!("<p class=\"crumbs\">{}</p>\n", crumbs.join(" › ")));
        body.push_str(&format!(
            "<h1>{}{} <span class=\"kind\">{}{}</span></h1>\n<p class=\"muted mono\">{}</p>\n",
            kind_icon(&kind),
            esc(&label),
            if record["virtual"] == true { format!("{} ", self.t("virtual")) } else { String::new() },
            esc(&kind),
            esc(&id)
        ));
        if let Some(description) = record["description"].as_str() {
            body.push_str(&format!("<p class=\"lead\">{}</p>\n", esc(description)));
        }
        if self.options.playground {
            body.push_str(&format!(
                "<p class=\"actions\"><a href=\"{root}playground/compose.html#around={}\">{}</a> · <a href=\"{root}playground/impact.html#failing={}\">{}</a></p>\n",
                esc(&id),
                self.t("Compose a view around it"),
                esc(&id),
                self.t("Simulate its failure")
            ));
        }
        if record["incomplete"] == true {
            let missing = strings(&record["missing"]);
            body.push_str(&format!("<p class=\"tag\">{}</p>\n", self.t("incomplete")));
            if !missing.is_empty() {
                body.push_str("<ul class=\"missing\">\n");
                for reason in &missing {
                    body.push_str(&format!("<li>{}</li>\n", esc(reason)));
                }
                body.push_str("</ul>\n");
            }
        }
        // The facts.
        let mut facts: Vec<(String, String)> = Vec::new();
        for (key, title) in
            [("owner", "Owner"), ("operator", "Operator"), ("site", "Site"), ("system", "System"), ("module", "Module")]
        {
            // A site or a system is not its own site or system.
            if let Some(value) = record[key].as_str().filter(|v| *v != id) {
                let shown = if key == "module" { esc(value) } else { self.resource_link(root, value) };
                facts.push((self.t(title).to_owned(), shown));
            }
        }
        if let Some(attributes) = record["attributes"].as_object() {
            for (key, value) in attributes {
                if ["label", "description", "question", "owner", "operator"].contains(&key.as_str()) {
                    continue;
                }
                let shown = match record["references"].get(key) {
                    Some(targets) => {
                        strings(targets).iter().map(|t| self.resource_link(root, t)).collect::<Vec<_>>().join(", ")
                    }
                    None => esc(&strings_or_text(value)),
                };
                facts.push((key.clone(), shown));
            }
        }
        if !facts.is_empty() {
            body.push_str("<dl class=\"facts\">\n");
            for (key, value) in &facts {
                body.push_str(&format!("<dt>{}</dt><dd>{value}</dd>\n", esc(key)));
            }
            body.push_str("</dl>\n");
        }
        let questions = strings(&record["questions"]);
        if !questions.is_empty() {
            body.push_str(&format!("<h2>{}</h2>\n<ul>\n", self.t("Open questions")));
            for q in &questions {
                body.push_str(&format!("<li>{}</li>\n", esc(q)));
            }
            body.push_str("</ul>\n");
        }
        // Lists of resources.
        let list = |body: &mut String, title: &'static str, ids: &[String]| {
            if ids.is_empty() {
                return;
            }
            body.push_str(&format!(
                "<h2>{} <span class=\"muted\">{}</span></h2>\n<ul class=\"list\">\n",
                self.t(title),
                ids.len()
            ));
            for i in ids {
                let kind = records.iter().find(|r| r["id"] == *i).map(|r| text(&r["kind"])).unwrap_or_default();
                body.push_str(&format!(
                    "<li>{}{} <span class=\"muted\">{}</span></li>\n",
                    kind_icon(&kind),
                    self.resource_link(root, i),
                    esc(&kind)
                ));
            }
            body.push_str("</ul>\n");
        };
        list(&mut body, "Contains", &strings(&record["children"]));
        list(&mut body, "Members", &strings(&record["members"]));
        list(&mut body, "Runs on it", &strings(&record["hosts"]));
        list(&mut body, "Runs here", &strings(&record["runs_here"]));
        // What this one owns, for a team.
        if kind == "team" {
            let owned: Vec<String> =
                records.iter().filter(|r| r["owner"] == id && r["id"] != id).map(|r| text(&r["id"])).collect();
            list(&mut body, "Owns", &owned);
        }
        // What it exchanges with, drawn by the browser.
        if let (Some(viz), Some(dot)) = (self.options.viz, self.neighbourhoods.get(&id)) {
            body.push_str(&format!(
                "<h2>{}</h2>\n<figure class=\"diagram\" data-viz=\"{}\"><script type=\"text/vnd.graphviz\">{}</script><p class=\"muted\">{}</p></figure>\n",
                self.t("Exchanges"),
                esc(viz),
                dot.replace("</script", "<\\/script"),
                self.t("Drawing…")
            ));
        }
        for (key, title) in [("outgoing", "Outgoing links"), ("incoming", "Incoming links")] {
            let links = record[key].as_array().cloned().unwrap_or_default();
            if links.is_empty() {
                continue;
            }
            body.push_str(&format!(
                "<h2>{} <span class=\"muted\">{}</span></h2>\n<table>\n<tr><th>{}</th><th>{}</th><th title=\"{}\">{}</th><th>{}</th><th>{}</th><th>{}</th></tr>\n",
                self.t(title),
                links.len(),
                if key == "outgoing" { self.t("To") } else { self.t("From") },
                self.t("Link"),
                esc(self.t("Where the data go, seen from this resource (exchange)")),
                self.t("Data"),
                self.t("Layers"),
                self.t("Carries"),
                self.t("Through")
            ));
            for l in &links {
                body.push_str(&format!(
                    "<tr><td>{}</td><td>{}</td><td>{}</td><td>{}</td><td>{}</td><td>{}{}</td></tr>\n",
                    self.resource_link(root, &text(&l["with"])),
                    self.link_cell(root, l),
                    self.data_seen_from(&text(&l["attributes"]["exchange"]), key == "outgoing"),
                    esc(&strings(&l["layers"]).join(", ")),
                    strings(&l["carries"]).iter().map(|c| self.resource_link(root, c)).collect::<Vec<_>>().join(", "),
                    self.way(root, &l["through_steps"]),
                    if l["through_deduced"] == true {
                        format!(" <span class=\"muted\">({})</span>", self.t("deduced"))
                    } else {
                        String::new()
                    }
                ));
            }
            body.push_str("</table>\n");
        }
        let failures = strings(&record["failures"]);
        if !failures.is_empty() {
            body.push_str(&format!(
                "<h2>{} <span class=\"muted\">{}</span></h2>\n<p class=\"muted\">{}</p>\n<p>",
                self.t("Depends on"),
                failures.len(),
                self.t("Each of these alone, failing, makes it unavailable.")
            ));
            body.push_str(&failures.iter().map(|f| self.resource_link(root, f)).collect::<Vec<_>>().join(", "));
            body.push_str("</p>\n");
        }
        let pairs: Vec<Vec<String>> = record["failure_pairs"].as_array().into_iter().flatten().map(strings).collect();
        if !pairs.is_empty() {
            body.push_str(&format!(
                "<h2>{} <span class=\"muted\">{}</span></h2>\n<p class=\"muted\">{}</p>\n<ul class=\"list\">\n",
                self.t("Redundancy"),
                pairs.len(),
                self.t("Each of these pairs, failing together, makes it unavailable; neither alone does.")
            ));
            for pair in &pairs {
                let links: Vec<String> = pair.iter().map(|f| self.resource_link(root, f)).collect();
                body.push_str(&format!("<li>{}</li>\n", links.join(" + ")));
            }
            body.push_str("</ul>\n");
        }
        if !views.is_empty() {
            body.push_str(&format!("<h2>{}</h2>\n<ul class=\"list\">\n", self.t("Shown in")));
            for (name, title) in views {
                body.push_str(&format!(
                    "<li><a href=\"{root}views/{}.html\">{}</a></li>\n",
                    file_name(name),
                    esc(title)
                ));
            }
            body.push_str("</ul>\n");
        }
        // Its last change, from git (`[history]`).
        let changed = match &record["changed"] {
            Value::Object(change) => format!(
                " · {} {} {} {} (<code>{}</code>)",
                self.t("changed on"),
                esc(&text(&change["date"])),
                self.t("by"),
                esc(&text(&change["author"])),
                esc(&text(&change["commit"]).chars().take(8).collect::<String>())
            ),
            _ => String::new(),
        };
        body.push_str(&format!(
            "<p class=\"muted\">{} <code>{}</code>{changed} · <a href=\"{root}api/resources/{}.json\">JSON</a></p>\n",
            self.t("Declared at"),
            esc(&text(&record["declared"])),
            file_name(&id)
        ));
        self.page(root, &label, &body)
    }
}

fn strings_or_text(value: &Value) -> String {
    match value {
        Value::Array(items) => items.iter().map(text).collect::<Vec<_>>().join(", "),
        other => text(other),
    }
}

fn frame_title(view: &Value, frame: &Value) -> String {
    let Some(id) = frame.as_str() else { return String::new() };
    view["frames"]
        .as_array()
        .into_iter()
        .flatten()
        .find(|f| f["id"] == id)
        .map(|f| text(&f["title"]))
        .unwrap_or_default()
}

/// Where the data of an edge or a link go, along a row of a table from its first column to its
/// second (`reversed`: the row from the target to the source): `→ push`, `← pull`, `↔ both`.
fn data_along(exchange: &str, reversed: bool) -> String {
    let arrow = match (exchange, reversed) {
        ("push", false) | ("pull", true) => "→",
        ("pull", false) | ("push", true) => "←",
        ("both", _) => "↔",
        _ => return String::new(),
    };
    format!("{arrow} <span class=\"muted\">{}</span>", esc(exchange))
}

fn plural(kind: &str, n: u64) -> String {
    if n == 1 { kind.to_owned() } else { crate::render::plural(kind) }
}

/// Mermaid for the browser, for the sequence diagrams of the site.
const MERMAID_CDN: &str = "https://cdn.jsdelivr.net/npm/mermaid@11.4.1/dist/mermaid.esm.min.mjs";

fn pretty(value: &Value) -> String {
    serde_json::to_string_pretty(value).expect("serializable") + "\n"
}

/// The `<svg …>…</svg>` of a rendering, without the XML prolog.
/// The `link` lines of a sequence diagram taken out: participant to page, and the text left.
fn participant_links(mermaid: &str) -> (Value, String) {
    let mut links = serde_json::Map::new();
    let mut text = String::new();
    for line in mermaid.lines() {
        let link = line.trim_start().strip_prefix("link ").and_then(|rest| {
            let (participant, target) = rest.split_once(": ")?;
            Some((participant.to_owned(), target.split_once(" @ ")?.1.to_owned()))
        });
        match link {
            Some((participant, href)) => {
                links.insert(participant, Value::String(href));
            }
            None => {
                text.push_str(line);
                text.push('\n');
            }
        }
    }
    (Value::Object(links), text)
}

/// Draws the sequence diagrams, then wraps the boxes of their participants in their links.
const MERMAID_SCRIPT: &str = r#"import mermaid from "{MERMAID_CDN}";
mermaid.initialize({ startOnLoad: false, theme: matchMedia("(prefers-color-scheme: dark)").matches ? "dark" : "default" });
await mermaid.run({ querySelector: ".mermaid" });
for (const figure of document.querySelectorAll("figure[data-links]")) {
  const links = JSON.parse(figure.dataset.links);
  for (const rect of figure.querySelectorAll("rect.actor[name]")) {
    const href = links[rect.getAttribute("name")];
    const group = rect.parentNode;
    if (!href || group.parentNode.localName === "a") continue;
    const a = document.createElementNS("http://www.w3.org/2000/svg", "a");
    a.setAttribute("href", href);
    a.setAttribute("target", "_blank");
    group.replaceWith(a);
    a.append(group);
  }
}"#;

fn svg_body(svg: &str) -> String {
    svg.find("<svg").map_or_else(|| svg.to_owned(), |at| svg[at..].to_owned())
}

/// The guide of the API for agents (`docs/api-agents.md`).
const AGENTS: &str = include_str!(concat!(env!("OUT_DIR"), "/api-agents.md"));

const CSS: &str = r#"
:root { --bg: #ffffff; --fg: #1f2328; --muted: #6b7280; --line: #d6dfec; --accent: #1d4ed8; --ok: #15803d; --ko: #b91c1c; --panel: #f3f6fb; --hl: #fff3bf; }
@media (prefers-color-scheme: dark) { :root { --bg: #1b1f23; --fg: #d1d5db; --muted: #9ca3af; --line: #30363d; --accent: #60a5fa; --ok: #4ade80; --ko: #f87171; --panel: #22272e; --hl: #3d3520; } }
* { box-sizing: border-box; }
body { margin: 0; font: 15px/1.5 -apple-system, "Segoe UI", Helvetica, Arial, sans-serif; color: var(--fg); background: var(--bg); }
a { color: var(--accent); text-decoration: none; } a:hover { text-decoration: underline; }
header { display: flex; flex-wrap: wrap; gap: 1rem 1.5rem; align-items: center; padding: .6rem 1.5rem; border-bottom: 1px solid var(--line); background: var(--panel); position: sticky; top: 0; z-index: 2; }
header .brand { font-weight: 700; color: var(--fg); font-size: 1.1rem; }
header nav a { margin-right: 1rem; color: var(--fg); }
.search { position: relative; margin-left: auto; min-width: 16rem; }
.search input { width: 100%; padding: .4rem .6rem; border: 1px solid var(--line); border-radius: 6px; background: var(--bg); color: var(--fg); }
.search ul { position: absolute; right: 0; left: 0; margin: .2rem 0 0; padding: .3rem 0; list-style: none; background: var(--bg); border: 1px solid var(--line); border-radius: 6px; max-height: 20rem; overflow: auto; box-shadow: 0 6px 20px rgba(0,0,0,.15); }
.search li a { display: block; padding: .3rem .7rem; color: var(--fg); } .search li a:hover, .search li a.active { background: var(--panel); text-decoration: none; }
.search li .kind { color: var(--muted); font-size: .85em; margin-left: .4rem; }
main { max-width: 72rem; margin: 0 auto; padding: 1.5rem; }
footer { max-width: 72rem; margin: 2rem auto; padding: 0 1.5rem; color: var(--muted); font-size: .85rem; }
h1 { font-size: 1.7rem; margin: .2rem 0 .6rem; } h2 { font-size: 1.15rem; margin: 1.8rem 0 .6rem; border-bottom: 1px solid var(--line); padding-bottom: .2rem; }
h1 .kind { font-size: .9rem; font-weight: 400; color: var(--muted); margin-left: .4rem; }
.icon { width: 1em; height: 1em; vertical-align: -.15em; margin-right: .35em; }
.lead { font-size: 1.05rem; } .muted { color: var(--muted); } .mono { font-family: ui-monospace, Consolas, monospace; font-size: .9rem; }
.crumbs { color: var(--muted); font-size: .9rem; margin: 0; }
.counts { list-style: none; padding: 0; display: flex; flex-wrap: wrap; gap: .4rem 1.5rem; }
.audience { margin: -.4rem 0 1rem; }
.card.audience { margin: 0; } .card.closed { opacity: .55; }
.counts a { color: var(--fg); } .counts a:hover b { color: var(--accent); }
.count { color: var(--muted); font-size: .85rem; font-weight: 400; }
.cards { display: grid; grid-template-columns: repeat(auto-fill, minmax(14rem, 1fr)); gap: .8rem; margin-bottom: 1rem; }
.card { display: block; border: 1px solid var(--line); border-radius: 8px; padding: .6rem; color: var(--fg); background: var(--panel); }
.card:hover { text-decoration: none; border-color: var(--accent); }
.card h3 { margin: .45rem 0 .15rem; font-size: .95rem; } .card p { margin: 0; color: var(--muted); font-size: .85rem; }
.thumb { height: 7.5rem; overflow: hidden; background: var(--bg); border-radius: 4px; display: flex; align-items: center; justify-content: center; }
.thumb svg, .thumb img { max-width: 100%; max-height: 100%; width: auto; height: auto; }
/* A diagram that would not read shrunk to its card: its top left corner, at a size that reads, fading out. */
.thumb.crop { justify-content: flex-start; align-items: flex-start;
  -webkit-mask-image: linear-gradient(to right, #000 80%, transparent), linear-gradient(to bottom, #000 70%, transparent); -webkit-mask-composite: source-in;
  mask-image: linear-gradient(to right, #000 80%, transparent), linear-gradient(to bottom, #000 70%, transparent); mask-composite: intersect; }
.thumb.crop img { flex: none; max-width: none; max-height: none; height: auto; }
/* The views as a list: a line each. */
h2 .shape { float: right; display: inline-flex; font-size: .8rem; font-weight: 400; }
h2 .new-view { float: right; margin-right: .8rem; font-size: .85rem; font-weight: 400; }
.shape button { font: inherit; color: var(--fg); background: var(--bg); border: 1px solid var(--line); padding: .05rem .6rem; cursor: pointer; }
.shape button:first-child { border-radius: 4px 0 0 4px; } .shape button:last-child { border-radius: 0 4px 4px 0; border-left: 0; }
.shape button[aria-pressed="true"] { background: var(--panel); color: var(--accent); font-weight: 600; }
.views.as-list .cards { grid-template-columns: minmax(0, 1fr); gap: 0; }
.views.as-list .card { display: flex; gap: 1rem; align-items: baseline; border: 0; border-bottom: 1px solid var(--line); border-radius: 0; background: none; padding: .3rem .2rem; }
.views.as-list .card:hover { background: var(--panel); }
.views.as-list .thumb { display: none; }
.views.as-list .card h3 { margin: 0; flex: 0 0 16rem; }
@media (max-width: 40rem) { .views.as-list .card { display: block; } }
/* The folders of the views, and the sites by hosting, folding. */
details.folder, details.hosting { margin: .6rem 0; }
details.folder > summary, details.hosting > summary { cursor: pointer; list-style: none; display: flex; align-items: baseline; gap: .45rem; margin-bottom: .5rem; }
details.folder > summary::-webkit-details-marker, details.hosting > summary::-webkit-details-marker { display: none; }
details.folder > summary::before, details.hosting > summary::before { content: "▸"; color: var(--muted); } details.folder[open] > summary::before, details.hosting[open] > summary::before { content: "▾"; }
details.folder > summary h3, details.folder > summary h4 { margin: 0; font-size: 1rem; }
details.folder details.folder { margin-left: 1rem; }
details.hosting > summary { font-weight: 600; }
ul.grid { list-style: none; padding: 0; margin: .3rem 0 .8rem; display: grid; grid-template-columns: repeat(auto-fill, minmax(15rem, 1fr)); gap: .1rem 1.5rem; }
ul.grid li { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
#filter { font: inherit; width: min(100%, 26rem); padding: .3rem .6rem; border: 1px solid var(--line); border-radius: 6px; background: var(--bg); color: var(--fg); }
/* The panel of the views: a button above the page on a narrow screen, the tree under it when
   asked; a column beside it on a wide one, unless its reader shut it. */
.side { font-size: .9rem; }
.frame > .side { padding: 1rem 1.5rem 0; }
.side-toggle { font: inherit; font-weight: 600; color: var(--fg); background: var(--panel); border: 1px solid var(--line); border-radius: 6px; padding: .25rem .7rem; cursor: pointer; }
.side-toggle::before { content: "☰ "; }
.frame:not(.flip) .tree { display: none; }
.tree { margin-top: .5rem; border: 1px solid var(--line); border-radius: 8px; padding: .4rem; max-height: 60vh; overflow: auto; }
.tree ul { list-style: none; margin: 0; padding: 0; } .tree ul ul { padding-left: .8rem; }
.tree a { display: block; color: var(--fg); padding: .08rem .4rem; border-radius: 4px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
.tree a:hover { background: var(--panel); text-decoration: none; }
.tree a[aria-current] { background: var(--panel); color: var(--accent); font-weight: 600; }
.tree summary { cursor: pointer; padding: .08rem .2rem; color: var(--muted); font-weight: 600; white-space: nowrap; }
@media (min-width: 75rem) {
  .frame { display: grid; grid-template-columns: 16rem minmax(0, 1fr); }
  .frame > .side { position: sticky; top: var(--head, 3.2rem); align-self: start; height: calc(100vh - var(--head, 3.2rem)); overflow: hidden auto; padding: 1rem .6rem 1rem 1rem; border-right: 1px solid var(--line); }
  .frame:not(.flip) .tree { display: block; border: 0; padding: 0; max-height: none; }
  .frame.flip { grid-template-columns: 3rem minmax(0, 1fr); }
  .frame.flip > .side { padding: 1rem .35rem; }
  .frame.flip .side-toggle { padding: .25rem .55rem; }
  .frame.flip .tree, .frame.flip .side-toggle .label, .frame.flip .side-toggle .count { display: none; }
  .frame.flip .side-toggle::before { content: "☰"; }
  .frame .diagram.wide { --wide: min(calc(100vw - 20rem), 140rem); }
  .frame.flip .diagram.wide { --wide: min(calc(100vw - 7rem), 140rem); }
}
.missing { margin: .3rem 0 0; padding-left: 1.2rem; font-size: .9rem; }
.mermaid { font-size: .9rem; }
.check.info { border-color: var(--accent); }
@media (max-width: 40rem) { table { display: block; overflow-x: auto; white-space: nowrap; } }
.thumb.empty { color: var(--muted); font-size: .85rem; }
.diagram { margin: 1rem 0; overflow: auto; border: 1px solid var(--line); border-radius: 8px; padding: .5rem; background: var(--bg); }
.movable { height: 75vh; margin: 1rem 0; border: 1px solid var(--line); border-radius: 8px; background: #fff; }
.diagram svg { max-width: 100%; height: auto; }
.diagram.wide { --wide: min(calc(100vw - 4rem), 140rem); width: var(--wide); max-width: none; margin-left: calc((100% - var(--wide)) / 2); }
tr[id], details[id] { scroll-margin-top: 5rem; } tr:target td { background: var(--hl); }
details.fold > summary { cursor: pointer; list-style: none; } details.fold > summary::-webkit-details-marker { display: none; }
details.fold > summary h2 { display: block; } details.fold > summary h2::before { content: "▸ "; color: var(--muted); } details.fold[open] > summary h2::before { content: "▾ "; }
.data a { font-weight: 600; }
.diagram a:hover { text-decoration: none; } .diagram a[*|href]:hover > text, .diagram a[*|href]:hover > g > text { text-decoration: underline; }
.list { list-style: none; padding: 0; } .list li { padding: .15rem 0; }
table { border-collapse: collapse; width: 100%; font-size: .92rem; } th, td { text-align: left; padding: .35rem .5rem; border-bottom: 1px solid var(--line); vertical-align: top; }
th { color: var(--muted); font-weight: 600; }
.facts { display: grid; grid-template-columns: max-content 1fr; gap: .25rem 1rem; } .facts dt { color: var(--muted); } .facts dd { margin: 0; }
.tag { display: inline-block; font-size: .8rem; color: var(--ko); border: 1px solid currentColor; border-radius: 4px; padding: 0 .3rem; }
.checks.ok a { color: var(--ok); } .checks.ko a { color: var(--ko); }
.check { border-left: 4px solid var(--line); padding-left: 1rem; margin: 1rem 0; } .check.ok { border-color: var(--ok); } .check.ko { border-color: var(--ko); }
.check .result { font-size: .85rem; font-weight: 400; color: var(--muted); }
.warning { color: var(--ko); } tr.error td:first-child { color: var(--ko); }
.toc a { margin-right: 1rem; } .actions { font-size: .9rem; }
pre.dot { font-size: .8rem; overflow: auto; }
@media print { header, footer, .actions, .search, .side, .shape { display: none; } .frame { display: block; } main { max-width: none; padding: 0; } }
"#;

/// The drawing of a view to move by hand, shared with the playground and the VS Code preview.
const MOVABLE: &str = include_str!("render/movable.js");
/// Zoom and move around the diagrams (`render/zoom.js`).
const ZOOM: &str = include_str!("render/zoom.js");

const JS: &str = r#"
(function () {
  const root = document.body.dataset.root || "";
  const input = document.getElementById("search");
  const results = document.getElementById("results");
  let index = null, active = -1;
  const fileName = (id) => id.replace(/[^A-Za-z0-9._-]/g, "_");
  // The height of the header, under which the panel of the views stays.
  const header = document.querySelector("header");
  const head = () => document.documentElement.style.setProperty("--head", header.offsetHeight + "px");
  head();
  addEventListener("resize", head);
  // Kept by the browser when it can: a private window or blocked storage forgets it.
  const remember = (key, value) => { try { if (value === undefined) return localStorage.getItem(key); localStorage.setItem(key, value); } catch { return null; } };
  // The panel of the views: folded on a narrow screen, unfolded on a wide one unless its reader
  // shut it (remembered); the view shown in sight.
  const frame = document.querySelector(".frame");
  if (frame) {
    const wide = matchMedia("(min-width: 75rem)");
    const toggle = frame.querySelector(".side-toggle");
    const sync = () => toggle.setAttribute("aria-expanded", String(wide.matches !== frame.classList.contains("flip")));
    const restore = () => { frame.classList.toggle("flip", wide.matches && remember("cadastre-side") === "shut"); sync(); };
    toggle.addEventListener("click", () => {
      frame.classList.toggle("flip");
      if (wide.matches) remember("cadastre-side", frame.classList.contains("flip") ? "shut" : "open");
      sync();
    });
    wide.addEventListener("change", restore);
    restore();
    const current = frame.querySelector(".tree [aria-current]");
    if (current && wide.matches) {
      const side = frame.querySelector(".side");
      side.scrollTop = Math.max(0, current.offsetTop - side.clientHeight / 2);
    }
  }
  // The views as cards or as a list, remembered.
  const views = document.querySelector(".views");
  const shapes = document.querySelectorAll(".shape button");
  if (views && shapes.length) {
    const shape = (name) => {
      views.classList.toggle("as-list", name === "list");
      for (const button of shapes) button.setAttribute("aria-pressed", String(button.dataset.shape === name));
    };
    shape(remember("cadastre-views") || "cards");
    for (const button of shapes) button.addEventListener("click", () => { shape(button.dataset.shape); remember("cadastre-views", button.dataset.shape); });
  }
  // A link to what a folded section holds opens it: `browse.html#server`, `index.html#views-network`.
  const reveal = () => {
    const target = location.hash.length > 1 && document.getElementById(decodeURIComponent(location.hash.slice(1)));
    if (!target) return;
    let opened = false;
    for (let fold = target.closest("details"); fold; fold = fold.parentElement?.closest("details")) {
      if (!fold.open) { fold.open = true; opened = true; }
    }
    if (opened) target.scrollIntoView();
  };
  reveal();
  addEventListener("hashchange", reveal);
  // The resources filtered as the filter is typed: the kinds with a match open, the others hidden.
  const filter = document.getElementById("filter");
  if (filter) filter.addEventListener("input", () => {
    const q = filter.value.trim().toLowerCase();
    for (const kind of document.querySelectorAll("details.kind")) {
      let shown = 0;
      for (const row of kind.querySelectorAll("tr")) {
        if (row.querySelector("th")) continue;
        const hit = !q || row.textContent.toLowerCase().includes(q);
        row.hidden = !hit;
        if (hit) shown++;
      }
      kind.hidden = q !== "" && shown === 0;
      kind.open = q ? shown > 0 : kind.dataset.open === "true";
      kind.querySelector(".count").textContent = q ? shown + " / " + kind.dataset.count : kind.dataset.count;
    }
  });
  // The diagrams of a page, zoomed with Ctrl + wheel and moved by dragging (zoom.js).
  const zoomable = (figure) => globalThis.cadastreZoom?.attach(figure, { language: document.documentElement.lang });
  for (const figure of document.querySelectorAll("figure.diagram")) if (figure.querySelector(":scope > svg")) zoomable(figure);
  async function load() {
    if (index) return index;
    const response = await fetch(root + "api/search.json");
    index = response.ok ? await response.json() : [];
    return index;
  }
  function show(items) {
    results.replaceChildren(...items.slice(0, 12).map((r) => {
      const li = document.createElement("li");
      const a = document.createElement("a");
      a.href = root + (r.href || "resources/" + fileName(r.id) + ".html");
      a.textContent = r.label;
      const kind = document.createElement("span");
      kind.className = "kind";
      kind.textContent = r.kind + (r.label !== r.id ? " · " + r.id : "");
      a.append(kind);
      li.append(a);
      return li;
    }));
    results.hidden = items.length === 0;
    active = -1;
  }
  input.addEventListener("input", async () => {
    const q = input.value.trim().toLowerCase();
    if (!q) return show([]);
    const all = await load();
    const starts = all.filter((r) => r.label.toLowerCase().startsWith(q) || r.id.toLowerCase().startsWith(q));
    const contains = all.filter((r) => !starts.includes(r) && r.text.toLowerCase().includes(q));
    show(starts.concat(contains));
  });
  input.addEventListener("keydown", (e) => {
    const links = [...results.querySelectorAll("a")];
    if (!links.length) return;
    if (e.key === "ArrowDown" || e.key === "ArrowUp") {
      e.preventDefault();
      active = (active + (e.key === "ArrowDown" ? 1 : -1) + links.length) % links.length;
      links.forEach((a, i) => a.classList.toggle("active", i === active));
    } else if (e.key === "Enter" && active >= 0) {
      location.href = links[active].href;
    } else if (e.key === "Escape") {
      show([]);
    }
  });
  document.addEventListener("click", (e) => { if (!e.target.closest(".search")) show([]); });
  // The diagrams given as DOT: drawn with Graphviz for the browser, their icons and dark theme
  // added by the module of the playground when the site ships it.
  const pending = [...document.querySelectorAll("[data-viz]")];
  if (pending.length) {
    const src = pending[0].dataset.viz;
    const script = document.createElement("script");
    script.src = src.startsWith("http") ? src : root + src;
    script.onload = async () => {
      const viz = await Viz.instance();
      let draw = (dot) => viz.renderString(dot, { format: "svg" });
      if (document.body.dataset.playground === "true") {
        try {
          const at = (path) => new URL(root + path, document.baseURI).href;
          const { load } = await import(at("playground/cadastre.js"));
          const cadastre = await load(at("playground/cadastre_wasm.wasm"));
          draw = (dot) => cadastre.draw(viz, dot);
        } catch (error) { console.warn("icons unavailable:", error); }
      }
      for (const box of pending) {
        try {
          const dot = box.querySelector("script").textContent;
          const svg = draw(dot);
          const element = new DOMParser().parseFromString(svg, "image/svg+xml").documentElement;
          if (box.classList.contains("thumb")) { element.removeAttribute("width"); element.removeAttribute("height"); }
          box.replaceChildren(document.importNode(element, true));
          if (box.matches("figure.diagram")) zoomable(box);
        } catch (error) {
          box.replaceChildren(Object.assign(document.createElement("p"), { textContent: document.body.dataset.cannotDraw + " " + error }));
        }
      }
    };
    script.onerror = () => { for (const box of pending) box.replaceChildren(Object.assign(document.createElement("p"), { textContent: document.body.dataset.noGraphviz })); };
    document.head.append(script);
  }
  // A view to move by hand: Cytoscape.js and its extensions from a CDN, then movable.js, given
  // the elements of the view laid out like its diagram.
  const CDN = "https://cdn.jsdelivr.net/npm/";
  const LIBRARIES = ["cytoscape@3.30.2/dist/cytoscape.min.js", "konva@7.0.3/konva.min.js",
    "cytoscape-context-menus@4.2.1/cytoscape-context-menus.js", "cytoscape-edge-editing@5.0.0/cytoscape-edge-editing.js"];
  const scriptOf = (src) => new Promise((resolve, reject) => {
    document.head.append(Object.assign(document.createElement("script"), { src, onload: resolve, onerror: reject }));
  });
  let libraries;
  for (const button of document.querySelectorAll("button.move")) {
    const figure = button.closest("p").nextElementSibling;
    const help = button.parentElement.querySelector(".move-help");
    const label = button.textContent;
    let box = null;
    button.onclick = async () => {
      if (box) {
        box.remove(); box = null;
        figure.hidden = false; help.hidden = true; button.textContent = label;
        return;
      }
      button.disabled = true;
      try {
        libraries ??= (async () => {
          document.head.append(Object.assign(document.createElement("link"), { rel: "stylesheet", href: CDN + "cytoscape-context-menus@4.2.1/cytoscape-context-menus.css" }));
          for (const library of LIBRARIES) await scriptOf(CDN + library);
          await scriptOf(root + "movable.js");
        })();
        await libraries;
        const elements = await (await fetch(button.dataset.elements)).json();
        box = Object.assign(document.createElement("div"), { className: "movable" });
        figure.after(box);
        figure.hidden = true; help.hidden = false; button.textContent = button.dataset.back;
        cadastreMovable.show(box, elements, { language: document.documentElement.lang });
      } catch (error) {
        console.warn("cannot move the view:", error);
      } finally {
        button.disabled = false;
      }
    };
  }
  // Served by `cadastre serve`: the page reloads itself once the site is generated again after
  // a change of the files (a static site has no `__version`).
  if (location.protocol.startsWith("http")) {
    const version = () => fetch(root + "__version", { cache: "no-store" }).then((r) => (r.ok ? r.text() : null));
    version().then((first) => {
      if (!first || first.startsWith("<")) return;
      setInterval(() => version().then((now) => { if (now && now !== first) location.reload(); }).catch(() => {}), 1500);
    }).catch(() => {});
  }
})();
"#;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn file_names() {
        assert_eq!(file_name("dc1.lan.web01"), "dc1.lan.web01");
        assert_eq!(file_name("a b/c"), "a_b_c");
    }
}

#[cfg(test)]
mod sequence_tests {
    #[test]
    fn participant_links_are_taken_out_of_the_sequence() {
        let mermaid = "sequenceDiagram
  participant n1 as shop
  link n1: Page @ ../resources/shop.html
  n1->>n1: work
";
        let (links, text) = super::participant_links(mermaid);
        assert_eq!(links, serde_json::json!({ "n1": "../resources/shop.html" }));
        assert_eq!(
            text,
            "sequenceDiagram
  participant n1 as shop
  n1->>n1: work
"
        );
    }
}
