//! Audiences: what a site publishes of a project for those who read it (`[audiences.<name>]` in
//! `cadastre.toml`). An audience lists the kinds it publishes; the resources of the other kinds
//! are in no page and no file of its site, nor is anything that names them. Documented in
//! `docs/audiences.md`.
//!
//! [`publish`] gives the compilation an audience reads: the project compiled whole (the checks,
//! the views and what the compiler deduces are those of the whole registry), then cut down to
//! what the audience may read. The site is built from it as from any compilation, so a page or a
//! record written later is cut down too.
//!
//! What is cut:
//!
//! - **resources**: those of a kind not published, and those within one (their qualified name
//!   holds its name);
//! - **what names them**: a reference key of a resource or a link designating one of them is
//!   left out, as written and as resolved (`on`, `through`); so are the hosts, the members, the
//!   failures and the ways deduced from the cabling, each list keeping what is published;
//! - **links**: those with an end not published;
//! - **views**: published whole or not at all. A view drawing a resource not published is left
//!   out, rather than drawn with holes a reader would take for the truth; so is a view written
//!   with the name of one (`where failures has fw01`): what it shows is said in those words;
//! - **checks**: those selecting a kind not published, written with the name of a resource not
//!   published, or whose result names one;
//! - **diagnostics**: all of them, their messages naming anything;
//! - **keys**: those the audience hides (`hide: ["ip", "url"]`), on every resource and link. A
//!   view showing one in a column or a label (`columns`, `node_labels`, `edge_labels`) is
//!   published without it; a view or a check written with one elsewhere (a filter, a grouping, a
//!   pivot) is not published.
//!
//! The texts written by the authors (a description, a label, a note) are published as written.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

use serde_json::{Value, json};

use crate::check::{Holder, Model};
use crate::diagnostic::{Diagnostic, Severity};
use crate::plan::{Check, View};
use crate::project::Compilation;
use crate::registry::{Attribute, Value as Literal};
use crate::registry::{Registry, ResourceId, ValueKind};
use crate::source::{FileId, SourceFile, Span};
use crate::view::{Graph, GraphEdge};

/// The name a resource not published has in the compilation of an audience: what would be
/// written if something still led to one. No file of a site holds it.
pub const WITHHELD: &str = "not-published";

/// An audience, as `cadastre.toml` declares it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Audience {
    /// Its name, the folder of its site (`applications`).
    pub name: String,
    pub title: Option<String>,
    pub description: Option<String>,
    /// The kinds it publishes, or groups of kinds; `None`: the whole project.
    pub kinds: Option<Vec<String>>,
    /// The keys it does not publish, on any resource or link (`ip`, `url`).
    pub hide: Vec<String>,
}

impl Audience {
    /// What its readers call it: its title, otherwise its name.
    pub fn title(&self) -> &str {
        self.title.as_deref().unwrap_or(&self.name)
    }
}

/// What the site of an audience leaves out, for the author who builds it: never written in the
/// site.
#[derive(Clone, Debug, Default)]
pub struct Withheld {
    /// How many resources and links of the project the site does not publish.
    pub resources: usize,
    pub links: usize,
    /// The resources of a published kind left out for being within a resource not published.
    pub within: Vec<String>,
    /// The views and the checks left out, each with why.
    pub views: Vec<(String, String)>,
    pub checks: Vec<(String, String)>,
    /// The keys hidden that no resource nor link has: a typo, likely.
    pub unused_keys: Vec<String>,
}

/// What a compilation publishes, when it is that of an audience (`Compilation::publication`).
#[derive(Clone, Debug)]
pub struct Publication {
    pub audience: Audience,
    /// The kinds published, the groups replaced by their kinds; `None`: every kind.
    pub kinds: Option<BTreeSet<String>>,
    /// The keys not published.
    pub hide: BTreeSet<String>,
    /// Whether each resource is published, by its index.
    visible: Vec<bool>,
    /// The registry and the model of the whole project: the views and the checks are evaluated
    /// on them. `None` for an audience reading everything, every key of it.
    whole: Option<(Registry, Model)>,
    /// The names of the resources not published, short and qualified: a text of the compiler
    /// holding one is not published.
    names: HashSet<String>,
    /// The qualified names of the resources published.
    published: HashSet<String>,
    pub withheld: Withheld,
    /// The views published without keys it hides, by name, with those keys: a column or a label
    /// taken out. Its readers are told, on the page and in the record of the view.
    pub without_keys: BTreeMap<String, Vec<String>>,
}

impl Publication {
    /// Whether the audience reads a part of the project only.
    pub fn partial(&self) -> bool {
        self.whole.is_some()
    }

    pub fn is_published(&self, id: ResourceId) -> bool {
        self.visible.get(id.0 as usize).copied().unwrap_or(false)
    }

    /// Whether a text of the compiler (a reason, the item of a check) names a resource not
    /// published: one of its words is the name of one, short or qualified, and is not the
    /// qualified name of a resource published.
    pub fn names_withheld(&self, text: &str) -> bool {
        self.word_withheld(text).is_some()
    }

    /// The first word of a text that names a resource not published: the name itself, when the
    /// word is one, otherwise the part of the word that is.
    fn word_withheld(&self, text: &str) -> Option<String> {
        text.split(|c: char| !(c.is_alphanumeric() || matches!(c, '.' | '-' | '_')))
            .map(|word| word.trim_matches('.'))
            .filter(|word| !word.is_empty() && !self.published.contains(*word))
            .find_map(|word| match self.names.contains(word) {
                true => Some(word.to_owned()),
                false => word.split('.').find(|part| self.names.contains(*part)).map(str::to_owned),
            })
    }

    /// The record of the audience in the API (`api/audience.json`, and the `audience` of
    /// `index.json` and `project.json`).
    pub fn record(&self) -> Value {
        json!({
            "name": self.audience.name,
            "title": self.audience.title(),
            "description": self.audience.description,
            // What is absent from a partial site is not published: it may well exist.
            "partial": self.partial(),
            "kinds": self.kinds,
            // The keys of the resources and of the links that are not published.
            "hide": self.hide,
        })
    }

    /// The keys it hides an item of `columns`, `node_labels` or `edge_labels` shows.
    fn hidden_in(&self, item: &str) -> Vec<String> {
        let path = item.split(" as ").next().unwrap_or(item);
        path.split(|c: char| !(c.is_alphanumeric() || matches!(c, '-' | '_')))
            .filter(|step| self.hide.contains(*step))
            .map(str::to_owned)
            .collect()
    }

    /// A view as its audience reads it: the keys it hides taken out of the options that only show
    /// keys (`columns`, `node_labels`, `edge_labels`), the rest as written; with the keys taken
    /// out. `Err` with why when every column of a table is a key it hides: the table would be
    /// another one.
    fn shown_view(&self, view: &View) -> Result<(View, BTreeSet<String>), String> {
        let mut shown = view.clone();
        let mut taken = BTreeSet::new();
        let Some(render) = &mut shown.render else { return Ok((shown, taken)) };
        for option in render.options.iter_mut().filter(|option| SHOWING.contains(&option.key.as_str())) {
            let items: Vec<Literal> = option.value.items().into_iter().cloned().collect();
            let mut kept = Vec::new();
            for item in items.iter() {
                let hidden = self.hidden_in(&crate::query::value_text(item));
                if hidden.is_empty() {
                    kept.push(item.clone());
                }
                taken.extend(hidden);
            }
            if kept.len() == items.len() {
                continue;
            }
            if kept.is_empty() && option.key == "columns" {
                return Err("every column of it is a key that is not published".to_owned());
            }
            let raw = format!("[{}]", kept.iter().map(|item| item.raw.as_str()).collect::<Vec<_>>().join(", "));
            option.value = Literal { raw, kind: ValueKind::List(kept), span: option.value.span };
        }
        Ok((shown, taken))
    }

    /// The first word of the code of a view or a check that is a key not published.
    fn key_withheld(&self, code: &str) -> Option<String> {
        code.split(|c: char| !(c.is_alphanumeric() || matches!(c, '.' | '-' | '_')))
            .flat_map(|word| word.split('.'))
            .find(|word| self.hide.contains(*word))
            .map(str::to_owned)
    }

    /// A graph evaluated on the whole project, without what its edges say of resources not
    /// published: what they carry, the devices they go through.
    fn trim(&self, graph: &mut Graph) {
        fn cut(publication: &Publication, edge: &mut GraphEdge) {
            let shown = |id: &ResourceId| publication.is_published(*id);
            edge.carries.retain(shown);
            edge.through.retain(shown);
            edge.via.retain(shown);
            edge.through_path.retain(shown);
            for step in &mut edge.through_steps {
                step.retain(shown);
            }
            edge.through_steps.retain(|step| !step.is_empty());
            // `egress of site paris-dc1`: a text naming where the way comes from.
            edge.through_origins.clear();
            // The keys of the links an edge is made of, when they are not published.
            let hidden = |key: &str| publication.hide.contains(key);
            if hidden("carries") {
                edge.carries.clear();
            }
            if hidden("through") {
                edge.through.clear();
                edge.via.clear();
                edge.through_path.clear();
                edge.through_steps.clear();
            }
            if hidden("description") {
                edge.descriptions.clear();
            }
            if hidden("question") {
                edge.questions.clear();
            }
            if hidden("exchange") {
                // Where it comes from says the exchange of each link (`a -> b : https/443 (push)`).
                edge.exchange = None;
                edge.provenance.clear();
            }
            if let Some(directions) = &mut edge.directions {
                for part in directions.iter_mut() {
                    cut(publication, part);
                }
            }
        }
        for edge in &mut graph.edges {
            cut(self, edge);
        }
        graph.down.retain(|id| self.is_published(*id));
    }

    /// Why a graph of the whole project is not published: the first thing it draws that the
    /// audience does not read; `None` when it draws nothing of the kind.
    fn withholds(&self, graph: &Graph, registry: &Registry, model: &Model) -> Option<String> {
        let named = |id: ResourceId| format!("{} {}", registry.resource(id).kind, registry.qualified_name(id));
        let hidden = |id: ResourceId| (!self.is_published(id)).then(|| named(id));
        let first = |ids: &mut dyn Iterator<Item = ResourceId>| {
            let mut found = None;
            for id in ids {
                found = hidden(id);
                if found.is_some() {
                    break;
                }
            }
            found
        };
        if let Some(found) = first(&mut graph.nodes.iter().copied()) {
            return Some(format!("it draws {found}"));
        }
        if let Some(found) = first(&mut graph.groups.iter().filter_map(|g| g.resource)) {
            return Some(format!("it frames {found}"));
        }
        if let Some(found) = first(&mut graph.failing.iter().copied()) {
            return Some(format!("its scenario fails {found}"));
        }
        fn parts(edge: &GraphEdge) -> Vec<&GraphEdge> {
            let mut out = vec![edge];
            out.extend(edge.directions.iter().flat_map(|d| d.iter()).flat_map(parts));
            out
        }
        for edge in graph.edges.iter().flat_map(parts) {
            let mut ends = [edge.source, edge.target]
                .into_iter()
                .chain(edge.connectors.iter().copied())
                .chain(edge.declared.iter().flat_map(|&(a, b)| [a, b]))
                // The links an edge is lifted from: their ends are in its tooltip.
                .chain(
                    edge.links
                        .iter()
                        .filter_map(|&link| model.link_ends.get(link).copied().flatten())
                        .flat_map(|(a, b)| [a, b]),
                );
            if let Some(found) = first(&mut ends) {
                return Some(format!("an edge of it comes from {found}"));
            }
        }
        for &process in &graph.processes {
            if let Some(found) = hidden(process).or_else(|| first(&mut participants(model, process).into_iter())) {
                return Some(format!("its process goes through {found}"));
            }
        }
        // A network path: the devices and the cables from one end to the other.
        if !graph.paths.is_empty() {
            let network = crate::path::Network::new(registry, model);
            for &(a, b) in &graph.paths {
                let Ok(way) = network.between(a, b) else {
                    return Some("it draws a network path that cannot be computed".to_owned());
                };
                let mut along = [a, b]
                    .into_iter()
                    .chain(way.steps.iter().flatten().copied())
                    .chain(way.cables.iter().chain(&way.internet).flat_map(|&(x, y)| [x, y]))
                    .chain(way.connectors.iter().copied());
                if let Some(found) = first(&mut along) {
                    return Some(format!("its network path goes through {found}"));
                }
            }
        }
        None
    }

    /// Why a check is not published: it selects a kind the audience does not read, it cannot be
    /// evaluated, or its result names a resource not published.
    fn withholds_check(&self, check: &Check, registry: &Registry, compilation: &Compilation) -> Option<String> {
        // Every kind is published: a check is left out for the keys it is written with only.
        let Some(kinds) = &self.kinds else { return None };
        let Some(select) = &check.view.select else {
            return Some("it selects every kind".to_owned());
        };
        // A check on edges without a `select` selects every kind, in place of its author: it is
        // a rule of the audience when some of the edges it is about, before its filters, are
        // between resources the audience reads (flows, not cables); then judged on its result.
        let written = select.span.file != check.span.file || select.span.start != check.span.start;
        for name in select.kinds.iter().filter(|_| written) {
            if let Some(kind) = registry.schema.expand(&name.text).into_iter().find(|kind| !kinds.contains(*kind)) {
                return Some(format!("it selects the kind {kind}"));
            }
        }
        if !written {
            let mut unfiltered = check.view.clone();
            for selector in &mut unfiltered.edges {
                selector.filter = None;
            }
            let graph = crate::view::evaluate(&unfiltered, registry, &compilation.model, &mut Vec::new());
            let read = |edge: &GraphEdge| self.is_published(edge.source) && self.is_published(edge.target);
            if !graph.edges.is_empty() && !graph.edges.iter().any(read) {
                return Some("its edges are between resources that are not published".to_owned());
            }
        }
        let outcome = crate::rules::outcome(compilation, check)?;
        if outcome.error.is_some() {
            return Some("it cannot be evaluated".to_owned());
        }
        outcome
            .selected
            .iter()
            .chain(&outcome.offending)
            .find(|item| self.names_withheld(&item.text))
            .map(|item| format!("its result names {}", item.text))
    }
}

/// Where a view, a check or a style of a file of plans starts: its file, the byte of its name, and
/// for a view or a check, whether it is a check and its index among them.
type Block = (FileId, usize, Option<(bool, usize)>);

/// The options of `render` that only show keys: a key the audience hides is taken out of them,
/// rather than the view left out.
const SHOWING: &[&str] = &["columns", "node_labels", "edge_labels"];

/// The spans of the words of a view that name nothing of the registry: its own name, the names
/// of its zones; and the options that only show keys ([`SHOWING`]), which are judged on their own.
fn not_names(view: &View) -> Vec<Span> {
    let mut spans = vec![view.span];
    spans.extend(view.zones.iter().map(|zone| zone.name.span));
    let showing = view.render.iter().flat_map(|render| &render.options);
    spans.extend(
        showing
            .filter(|option| SHOWING.contains(&option.key.as_str()))
            .map(|option: &Attribute| Span { end: option.value.span.end.max(option.key_span.end), ..option.key_span }),
    );
    spans
}

/// The text of a block of plans starting at the byte `start` of its file, with the spans of
/// `blanks` written as spaces: the same length, the same places.
fn blanked(text: &str, start: usize, file: FileId, blanks: &[Span]) -> String {
    let mut out = text.to_owned();
    for span in blanks.iter().filter(|span| span.file == file && span.start >= start && span.end >= span.start) {
        let (from, to) = (span.start - start, span.end - start);
        if to <= out.len() && out.is_char_boundary(from) && out.is_char_boundary(to) {
            out.replace_range(from..to, &" ".repeat(to - from));
        }
    }
    out
}

/// The text of a view or a check without its strings and its comments: its words of the
/// language and the names it is written with.
fn code(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '"' => {
                while let Some(inner) = chars.next() {
                    match inner {
                        '\\' => {
                            chars.next();
                        }
                        '"' => break,
                        _ => {}
                    }
                }
                out.push(' ');
            }
            '/' if chars.peek() == Some(&'/') => {
                for inner in chars.by_ref() {
                    if inner == '\n' {
                        break;
                    }
                }
                out.push('\n');
            }
            _ => out.push(c),
        }
    }
    out
}

/// The resources a process goes through: the ends of its steps, and of the links they take.
fn participants(model: &Model, process: ResourceId) -> Vec<ResourceId> {
    let mut out = Vec::new();
    for step in model.processes.get(&process).into_iter().flatten().filter_map(|event| event.step()) {
        out.push(step.source);
        out.extend(step.target);
        for &link in &step.links {
            out.extend(model.link_ends.get(link).copied().flatten().into_iter().flat_map(|(a, b)| [a, b]));
        }
    }
    out
}

impl Compilation {
    /// The audience this compilation is published for, if any.
    pub fn audience(&self) -> Option<&Publication> {
        self.publication.as_deref()
    }

    /// The resources of the project: those published, for the compilation of an audience.
    pub fn ids(&self) -> impl Iterator<Item = ResourceId> + '_ {
        self.registry.ids().filter(|&id| self.is_published(id))
    }

    pub fn is_published(&self, id: ResourceId) -> bool {
        self.publication.as_ref().is_none_or(|publication| publication.is_published(id))
    }

    /// The registry and the model a view or a check is evaluated on: those of the whole project,
    /// for the compilation of an audience too (a filter on a key the audience does not read
    /// keeps what it keeps).
    pub fn whole(&self) -> (&Registry, &Model) {
        match self.publication.as_ref().and_then(|publication| publication.whole.as_ref()) {
            Some((registry, model)) => (registry, model),
            None => (&self.registry, &self.model),
        }
    }

    /// A view evaluated, as its readers see it: on the whole project, then, for an audience,
    /// without what its edges say of resources not published. A view of the compilation of an
    /// audience draws published resources only ([`publish`] leaves the others out).
    pub fn evaluate(&self, view: &View, diagnostics: &mut Vec<Diagnostic>) -> Graph {
        let (registry, model) = self.whole();
        let mut graph = crate::view::evaluate(view, registry, model, diagnostics);
        if let Some(publication) = self.publication.as_ref().filter(|publication| publication.partial()) {
            publication.trim(&mut graph);
            // A warning of the evaluation names what it is about.
            diagnostics.retain(|d| d.severity == Severity::Error);
        }
        graph
    }
}

/// The compilation an audience reads: the project compiled from `files`, cut down to what the
/// audience publishes (see the module). `Err` when the audience names a kind the project does
/// not have.
pub fn publish(compilation: &Compilation, files: &[SourceFile], audience: &Audience) -> Result<Compilation, String> {
    let registry = &compilation.registry;
    let hide: BTreeSet<String> = audience.hide.iter().cloned().collect();
    if audience.kinds.is_none() && hide.is_empty() {
        let mut published = compilation.clone();
        published.publication = Some(Box::new(Publication {
            audience: audience.clone(),
            kinds: None,
            hide,
            visible: vec![true; registry.resources.len()],
            whole: None,
            names: HashSet::new(),
            published: HashSet::new(),
            withheld: Withheld::default(),
            without_keys: BTreeMap::new(),
        }));
        return Ok(published);
    }
    let mut kinds: Option<BTreeSet<String>> = None;
    for name in audience.kinds.iter().flatten() {
        // A kind, or a group of kinds; with the kinds of the project that are like it, as in a
        // `select`.
        let named = registry.schema.expand(name);
        if named.is_empty() {
            return Err(format!("audience {}: unknown kind {name}", audience.name));
        }
        kinds.get_or_insert_default().extend(named.into_iter().map(str::to_owned));
    }
    if audience.kinds.is_some() {
        kinds.get_or_insert_default();
    }
    // A resource is published with everything it is within: its qualified name holds their names.
    let of_kind = |id: ResourceId| kinds.as_ref().is_none_or(|kinds| kinds.contains(&registry.resource(id).kind));
    let visible: Vec<bool> = registry.ids().map(|id| of_kind(id) && registry.ancestors(id).all(of_kind)).collect();
    let shown = |id: ResourceId| visible[id.0 as usize];
    let mut withheld = Withheld {
        resources: visible.iter().filter(|v| !**v).count(),
        within: registry.ids().filter(|&id| of_kind(id) && !shown(id)).map(|id| registry.qualified_name(id)).collect(),
        ..Withheld::default()
    };
    let (mut names, mut published) = (HashSet::new(), HashSet::new());
    for id in registry.ids() {
        if shown(id) {
            published.insert(registry.qualified_name(id));
        } else {
            names.insert(registry.resource(id).name.clone());
            names.insert(registry.qualified_name(id));
        }
    }

    let model = &compilation.model;
    let link_shown = |index: usize| {
        model.link_ends.get(index).copied().flatten().is_some_and(|(source, target)| shown(source) && shown(target))
    };
    withheld.links = (0..model.link_ends.len()).filter(|&i| model.link_ends[i].is_some() && !link_shown(i)).count();
    let holder_shown = |holder: Holder| match holder {
        Holder::Resource(id) => shown(id),
        Holder::Link(index) => link_shown(index),
    };
    let errors = compilation.has_errors();
    // A reference key designating a resource not published is left out as written: its value
    // is the names of what it designates. In a project with errors a name may resolve to
    // nothing (it designates two resources): a key written with the name of a resource not
    // published is left out too.
    let names_hidden = |holder: Holder, attribute: &crate::registry::Attribute| {
        hide.contains(&attribute.key)
            || model.reference(holder, &attribute.key).iter().any(|&target| !shown(target))
            || errors
                && attribute.value.items().into_iter().any(|item| {
                    matches!(item.kind, ValueKind::Identifier | ValueKind::QualifiedName)
                        && (names.contains(&item.raw) || item.raw.split('.').any(|part| names.contains(part)))
                })
    };

    let mut cut = Registry::clone(registry);
    for id in registry.ids() {
        let resource = &mut cut.resources[id.0 as usize];
        if shown(id) {
            resource.attributes.retain(|attribute| !names_hidden(Holder::Resource(id), attribute));
            resource.children.retain(|&child| shown(child));
        } else {
            resource.name = WITHHELD.to_owned();
            resource.attributes.clear();
        }
    }
    for (index, link) in cut.links.iter_mut().enumerate() {
        if link_shown(index) {
            link.attributes.retain(|attribute| !names_hidden(Holder::Link(index), attribute));
        } else {
            link.name = None;
            link.attributes.clear();
        }
    }
    // The keys hidden that nothing has: said to the author.
    let written = |key: &String| {
        registry.resources.iter().any(|resource| resource.attribute(key).is_some())
            || registry.links.iter().any(|link| link.attribute(key).is_some())
    };
    withheld.unused_keys = hide.iter().filter(|key| !written(key)).cloned().collect();
    // A process is published whole, as a view: with every resource its steps go through.
    let process_shown = |process: ResourceId| shown(process) && participants(model, process).into_iter().all(shown);
    cut.processes.retain(|process| process_shown(process.id));
    cut.selections.retain(|(id, _)| shown(*id));

    let publication = Publication {
        audience: audience.clone(),
        kinds,
        hide: hide.clone(),
        visible: visible.clone(),
        whole: Some((registry.clone(), Model::clone(model))),
        names,
        published,
        withheld: Withheld::default(),
        without_keys: BTreeMap::new(),
    };

    let kept = |ids: &[ResourceId]| ids.iter().copied().filter(|&id| shown(id)).collect::<Vec<_>>();
    let by_resource = |map: &HashMap<ResourceId, Vec<ResourceId>>| -> HashMap<ResourceId, Vec<ResourceId>> {
        map.iter()
            .filter(|(id, _)| shown(**id))
            .map(|(id, list)| (*id, kept(list)))
            .filter(|(_, l)| !l.is_empty())
            .collect()
    };
    // What the model computes when first asked: computed on the whole project, then cut.
    let ids = model.link_ids(registry).to_vec();
    if let Some(first) = registry.ids().next() {
        model.failures_of(registry, first);
        model.hosting_failures_of(registry, first);
        model.failure_pairs_of(registry, first);
        model.takes_down(registry, first);
    }
    let computed = |lock: &std::sync::OnceLock<HashMap<ResourceId, Vec<ResourceId>>>| {
        std::sync::OnceLock::from(lock.get().map(by_resource).unwrap_or_default())
    };
    let through_steps: HashMap<usize, Vec<Vec<ResourceId>>> = model
        .through_steps
        .iter()
        .filter(|(index, _)| link_shown(**index))
        .map(|(index, steps)| (*index, steps.iter().map(|step| kept(step)).filter(|step| !step.is_empty()).collect()))
        .filter(|(_, steps): &(usize, Vec<Vec<ResourceId>>)| !steps.is_empty())
        .collect();
    let cut_model = Model {
        references: model
            .references
            .iter()
            .filter(|((holder, key), _)| holder_shown(*holder) && !hide.contains(key))
            .map(|(key, targets)| (key.clone(), kept(targets)))
            .filter(|(_, targets)| !targets.is_empty())
            .collect(),
        link_ends: (0..model.link_ends.len()).map(|i| model.link_ends[i].filter(|_| link_shown(i))).collect(),
        processes: model
            .processes
            .iter()
            .filter(|(process, _)| process_shown(**process))
            .map(|(process, events)| (*process, events.clone()))
            .collect(),
        incomplete: model.incomplete.iter().copied().filter(|&id| shown(id)).collect(),
        incomplete_reasons: model
            .incomplete_reasons
            .iter()
            .filter(|(id, _)| shown(**id))
            .map(|(id, reasons)| {
                (*id, reasons.iter().filter(|reason| !publication.names_withheld(reason)).cloned().collect())
            })
            .collect(),
        // What runs on a resource is its `on`, read the other way.
        hosts: if hide.contains("on") { HashMap::new() } else { by_resource(&model.hosts) },
        satellites: model.satellites,
        // A way deduced from an egress says where it comes from (`egress of site paris-dc1`):
        // the link keeps that its way is deduced, when devices of it are published.
        deduced_through: model
            .deduced_through
            .keys()
            .filter(|index| link_shown(**index) && !kept(model.reference(Holder::Link(**index), "through")).is_empty())
            .map(|index| (*index, Vec::new()))
            .collect(),
        through_steps,
        failures: computed(&model.failures),
        hosting_failures: computed(&model.hosting_failures),
        failure_pairs: std::sync::OnceLock::from(
            model
                .failure_pairs
                .get()
                .into_iter()
                .flatten()
                .filter(|(id, _)| shown(**id))
                .map(|(id, pairs)| {
                    (*id, pairs.iter().copied().filter(|&(a, b)| shown(a) && shown(b)).collect::<Vec<_>>())
                })
                .filter(|(_, pairs)| !pairs.is_empty())
                .collect::<HashMap<_, _>>(),
        ),
        takes_down: computed(&model.takes_down),
        names: Vec::new(),
        link_names: Vec::new(),
        changes: model.changes.iter().filter(|(id, _)| shown(**id)).map(|(id, c)| (*id, c.clone())).collect(),
        // The identifier of a link is the one it has in the site of the whole project.
        link_ids: std::sync::OnceLock::from(
            ids.into_iter().enumerate().map(|(index, id)| id.filter(|_| link_shown(index))).collect::<Vec<_>>(),
        ),
    };

    // The views and the checks written with the name of a resource not published (in a filter,
    // a scenario, a path): what such a view shows is said in those words. Its text runs from its
    // name to the next view, check or style of its file; its strings and comments are the words
    // of its authors, published as written.
    // Each with its file, where its name starts, and what it is: a view or a check and its index.
    let mut blocks: Vec<Block> = Vec::new();
    blocks
        .extend(compilation.plans.views.iter().enumerate().map(|(i, v)| (v.span.file, v.span.start, Some((false, i)))));
    blocks
        .extend(compilation.plans.checks.iter().enumerate().map(|(i, c)| (c.span.file, c.span.start, Some((true, i)))));
    blocks.extend(compilation.plans.project_styles.iter().map(|style| (style.span.file, style.span.start, None)));
    blocks.sort_by_key(|(file, start, _)| (file.0, *start));
    let mut naming: HashMap<(bool, usize), String> = HashMap::new();
    for (at, (file, start, block)) in blocks.iter().enumerate() {
        let (Some(block), Some(source)) = (block, files.get(file.0 as usize)) else { continue };
        let end = match blocks.get(at + 1) {
            Some((next, end, _)) if next == file => *end,
            _ => source.text.len(),
        };
        let Some(text) = source.text.get(*start..end) else { continue };
        let view = match block {
            (false, index) => &compilation.plans.views[*index],
            (true, index) => &compilation.plans.checks[*index].view,
        };
        let text = code(&blanked(text, *start, *file, &not_names(view)));
        if let Some(word) = publication.word_withheld(&text) {
            // The name as the compiler resolved it, when it did: the first in the block that
            // designates a resource not published; otherwise the word, and what it names.
            let in_block = |span: &Span| span.file == *file && span.start >= *start && span.end <= end;
            let mut names: Vec<&(Span, Vec<ResourceId>)> =
                model.names.iter().filter(|(span, _)| in_block(span)).collect();
            names.sort_by_key(|(span, _)| span.start);
            let resolved = names.into_iter().find_map(|(_, targets)| targets.iter().copied().find(|&id| !shown(id)));
            let named = resolved
                .or_else(|| {
                    registry.ids().find(|&id| {
                        !shown(id) && (registry.qualified_name(id) == word || registry.resource(id).name == word)
                    })
                })
                .map(|id| format!("{} {}", registry.resource(id).kind, registry.qualified_name(id)))
                .unwrap_or(word);
            naming.insert(*block, format!("it is written with the name of {named}"));
        } else if let Some(key) = publication.key_withheld(&text) {
            // A filter on a key says which resources have it, and its value.
            naming.insert(*block, format!("it is written with the key {key}"));
        }
    }
    // The views and the checks, evaluated on the whole project: published whole or not at all.
    let mut without_keys = BTreeMap::new();
    let mut plans = compilation.plans.clone();
    plans.views.clear();
    plans.checks.clear();
    // A project with errors publishes neither: nothing is evaluated, and their names alone say
    // what they are about.
    for (index, view) in compilation.plans.views.iter().enumerate().filter(|_| !errors) {
        let mut diagnostics = Vec::new();
        let graph = crate::view::evaluate(view, registry, model, &mut diagnostics);
        let why = match diagnostics.iter().any(|d| d.severity == Severity::Error) {
            true => Some("it cannot be evaluated".to_owned()),
            false => publication.withholds(&graph, registry, model).or_else(|| naming.get(&(false, index)).cloned()),
        };
        match why.map(Err).unwrap_or_else(|| publication.shown_view(view)) {
            Err(why) => withheld.views.push((view.name.clone(), why)),
            Ok((shown, taken)) => {
                if !taken.is_empty() {
                    without_keys.insert(shown.name.clone(), taken.into_iter().collect());
                }
                plans.views.push(shown)
            }
        }
    }
    for (index, check) in compilation.plans.checks.iter().enumerate().filter(|_| !errors) {
        let why =
            publication.withholds_check(check, registry, compilation).or_else(|| naming.get(&(true, index)).cloned());
        match why {
            Some(why) => withheld.checks.push((check.name.clone(), why)),
            None => plans.checks.push(check.clone()),
        }
    }
    // The diagnostics name what they are about: a project with errors says it has some, and no
    // more.
    let nowhere = Span { file: FileId(0), start: 0, end: 0, line: 0, column: 0 };
    let diagnostics = match errors {
        true => vec![Diagnostic { spans: Vec::new(), ..Diagnostic::error("the project has errors", nowhere) }],
        false => Vec::new(),
    };
    Ok(Compilation {
        registry: cut,
        model: cut_model,
        plans,
        diagnostics,
        modules: compilation.modules.clone(),
        language: compilation.language,
        publication: Some(Box::new(Publication { withheld, without_keys, ..publication })),
    })
}

/// The files of a compilation something published is declared in, by index: what an audience
/// may know of the files of the project.
pub(crate) fn files_published(compilation: &Compilation) -> BTreeSet<usize> {
    let registry = &compilation.registry;
    let mut files: BTreeSet<usize> =
        compilation.ids().map(|id| registry.resource(id).name_span.file.0 as usize).collect();
    for (index, link) in registry.links.iter().enumerate() {
        if compilation.model.link_ends.get(index).copied().flatten().is_some() {
            files.insert(link.span.file.0 as usize);
        }
    }
    files.extend(compilation.plans.views.iter().map(|view| view.span.file.0 as usize));
    files.extend(compilation.plans.checks.iter().map(|check| check.span.file.0 as usize));
    files
}
