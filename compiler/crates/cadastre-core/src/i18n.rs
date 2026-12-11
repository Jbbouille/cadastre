//! The languages of what Cadastre writes for its readers: the site, the words of the diagrams.
//!
//! The language itself stays in English, as every language does (`site`, `server`, `on`); the
//! contents of a project (labels, descriptions, titles) are in the language of its authors. What
//! is translated is what the tools say around them. English is the key of every text, so that
//! a text missing from a catalogue falls back to it, readable.

/// A language of the readers. `En` is the default and the key of the catalogues.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Language {
    #[default]
    En,
    Fr,
}

impl Language {
    /// The languages known, by their code.
    pub const ALL: &[Language] = &[Language::En, Language::Fr];

    /// A language from its code (`en`, `fr`, `fr-FR`).
    pub fn parse(code: &str) -> Option<Self> {
        let code = code.trim().to_ascii_lowercase();
        let main = code.split(['-', '_']).next().unwrap_or_default();
        match main {
            "en" => Some(Self::En),
            "fr" => Some(Self::Fr),
            _ => None,
        }
    }

    pub fn code(self) -> &'static str {
        match self {
            Self::En => "en",
            Self::Fr => "fr",
        }
    }

    /// The text in this language, from its English; the English when the catalogue has none.
    pub fn text(self, english: &'static str) -> &'static str {
        let catalogue: &[(&str, &str)] = match self {
            Self::En => return english,
            Self::Fr => FR,
        };
        catalogue.iter().find(|(en, _)| *en == english).map_or(english, |(_, text)| text)
    }

    /// The plural of a word counted: `n` of them.
    pub fn plural(self, english_singular: &'static str, n: u64) -> String {
        let singular = self.text(english_singular);
        if n == 1 {
            return singular.to_owned();
        }
        match self {
            Self::En => crate::render::plural(singular),
            Self::Fr => {
                if singular.ends_with('s') || singular.ends_with('x') {
                    singular.to_owned()
                } else {
                    format!("{singular}s")
                }
            }
        }
    }
}

/// French.
const FR: &[(&str, &str)] = &[
    // The site: its header and its pages.
    ("Views", "Vues"),
    ("Resources", "Ressources"),
    ("Checks", "Vérifications"),
    ("API", "API"),
    // The home page, the panel of the views, the resources.
    ("Show the views as", "Afficher les vues en"),
    ("Thumbnails", "Vignettes"),
    ("List", "Liste"),
    ("Show or hide the views", "Afficher ou masquer les vues"),
    ("hosting not stated", "hébergement non précisé"),
    ("Filter the resources: name, label, site…", "Filtrer les ressources : nom, libellé, site…"),
    ("Filter the resources", "Filtrer les ressources"),
    ("+ New view", "+ Nouvelle vue"),
    ("Change it in the composer", "La modifier dans l'éditeur"),
    ("Compose a view around it", "Composer une vue autour"),
    ("Simulate its failure", "Simuler sa panne"),
    ("Failures", "Pannes"),
    // The default theme in the legends of the diagrams.
    ("Assumed link", "Lien supposé"),
    ("Doubtful link", "Lien douteux"),
    ("Trigger", "Déclenchement"),
    ("External", "Externe"),
    ("Assumed resource", "Ressource supposée"),
    ("Doubtful resource", "Ressource douteuse"),
    ("Failing", "En panne"),
    ("Redundancy", "Redondance"),
    (
        "Each of these pairs, failing together, makes it unavailable; neither alone does.",
        "Chacune de ces paires, en panne ensemble, la rend indisponible ; aucune de ses deux ressources seule ne le fait.",
    ),
    ("Unavailable", "Indisponible"),
    ("Playground", "Bac à sable"),
    ("Search a resource…", "Chercher une ressource…"),
    ("Search a resource, a view, a link…", "Chercher une ressource, une vue, un lien…"),
    ("Links", "Liens"),
    ("Link", "Lien"),
    ("Data", "Données"),
    ("sends", "envoie"),
    ("receives", "reçoit"),
    ("both ways", "dans les deux sens"),
    ("step", "étape"),
    ("Steps of processes", "Étapes de processus"),
    ("Exchanges", "Échanges"),
    ("Where the data go, seen from this resource (exchange)", "Où vont les données, vu de cette ressource (exchange)"),
    (
        "Where the data go: → from the first column to the second, ← back (exchange)",
        "Où vont les données : → de la première colonne vers la deuxième, ← en retour (exchange)",
    ),
    (
        "{source} sends the data to {target} (push), opening the connection.",
        "{source} envoie les données à {target} (push), en ouvrant la connexion.",
    ),
    (
        "{source} fetches the data from {target} (pull), opening the connection.",
        "{source} vient chercher les données chez {target} (pull), en ouvrant la connexion.",
    ),
    (
        "{source} and {target} exchange data both ways (both); {source} opens the connection.",
        "{source} et {target} échangent des données dans les deux sens (both) ; {source} ouvre la connexion.",
    ),
    (
        "{source} opens the connection to {target}; where the data go is not written (exchange: push, pull or both).",
        "{source} ouvre la connexion vers {target} ; le sens des données n'est pas écrit (exchange: push, pull ou both).",
    ),
    (
        "Every link of the registry, from the resource opening the connection; Data says where the data go: → along the link, ← back.",
        "Tous les liens du registre, depuis la ressource qui ouvre la connexion ; Données dit où vont les données : → dans le sens du lien, ← en retour.",
    ),
    ("Search a resource", "Chercher une ressource"),
    ("Generated by", "Généré par"),
    // The audience of a site (`[audiences]` in `cadastre.toml`).
    ("Audience", "Audience"),
    ("Audience:", "Audience :"),
    (
        "A part of the project: what is absent here is not published.",
        "Une partie du projet : ce qui est absent ici n'est pas publié.",
    ),
    ("This site publishes the whole project.", "Ce site publie tout le projet."),
    (
        "This site publishes a part of the project. What is absent here is not published: it may well exist.",
        "Ce site publie une partie du projet. Ce qui est absent ici n'est pas publié : cela peut très bien exister.",
    ),
    ("Published here", "Publié ici"),
    ("How a project is published for several audiences", "Comment un projet est publié pour plusieurs audiences"),
    // The page before the sites of the audiences.
    (
        "This map is published for several audiences, each with its own readers. Open the one you have access to.",
        "Cette cartographie est publiée pour plusieurs audiences, chacune avec ses lecteurs. Ouvrez celle à laquelle vous avez accès.",
    ),
    ("The whole project.", "Tout le projet."),
    ("A part of the project:", "Une partie du projet :"),
    ("You do not have access to it.", "Vous n'y avez pas accès."),
    (
        "The resources of these kinds, the links between them, the views drawing nothing else and the checks on them.",
        "Les ressources de ces kinds, les liens entre elles, les vues qui ne dessinent rien d'autre et les vérifications qui portent sur elles.",
    ),
    ("Not published here", "Non publié ici"),
    (
        "These keys of the resources and of the links, wherever they are written: a view showing one in a column or a label is published without it, a view or a check filtering or grouping on one is not published:",
        "Ces clés des ressources et des liens, partout où elles sont écrites : une vue qui en affiche une dans une colonne ou une étiquette est publiée sans elle, une vue ou une vérification qui filtre ou regroupe sur l'une d'elles n'est pas publiée :",
    ),
    (
        "Published without the keys this site does not publish, taken out of its columns or its labels:",
        "Publiée sans les clés que ce site ne publie pas, retirées de ses colonnes ou de ses étiquettes :",
    ),
    ("Without the keys:", "Sans les clés :"),
    (
        "The resources of the other kinds, and what is within them.",
        "Les ressources des autres kinds, et ce qu'elles contiennent.",
    ),
    (
        "What names them: the key of a resource or of a link designating one of them (what an application runs on, the devices a flow goes through), and what the compiler deduces through them.",
        "Ce qui les nomme : la clé d'une ressource ou d'un lien qui désigne l'une d'elles (ce sur quoi tourne une application, les équipements qu'un flux traverse), et ce que le compilateur déduit à travers elles.",
    ),
    (
        "The views drawing one of them or written with its name, and the checks on them: a view is published whole or not at all.",
        "Les vues qui dessinent l'une d'elles ou sont écrites avec son nom, et les vérifications qui portent sur elles : une vue est publiée entière ou pas du tout.",
    ),
    (
        "The diagnostics of the compiler, and the playground with the sources of the project.",
        "Les diagnostics du compilateur, et le playground avec les sources du projet.",
    ),
    (
        "the audience this site is published for: its name, title, kinds, and whether it holds a part of the project only (partial)",
        "l'audience pour laquelle ce site est publié : son nom, son titre, ses kinds, et s'il ne contient qu'une partie du projet (partial)",
    ),
    ("JSON model", "modèle JSON"),
    ("Home", "Accueil"),
    ("resource", "ressource"),
    ("link", "lien"),
    ("check", "vérification"),
    ("failing", "en échec"),
    ("to know", "à connaître"),
    (
        "The project has {n} error(s): the views are not drawn until they are fixed (see <a href=\"checks.html\">Checks</a>).",
        "Le projet a {n} erreur(s) : les vues ne sont pas dessinées tant qu'elles ne sont pas corrigées (voir <a href=\"checks.html\">Vérifications</a>).",
    ),
    ("no diagram", "pas de diagramme"),
    ("Systems", "Systèmes"),
    ("Sites", "Sites"),
    (
        "Every resource of the registry, by kind; what is within another one (an interface, a component) is on its page.",
        "Chaque ressource du registre, par genre ; ce qui est dans une autre (une interface, un composant) est sur sa page.",
    ),
    ("Name", "Nom"),
    ("Label", "Libellé"),
    ("Site", "Site"),
    ("System", "Système"),
    ("Owner", "Responsable"),
    ("Operator", "Exploitant"),
    ("Module", "Module"),
    ("incomplete", "incomplet"),
    (
        "The rules of the project, run on its registry: its tests.",
        "Les règles du projet, exécutées sur son registre : ses tests.",
    ),
    ("No check in this project.", "Aucune vérification dans ce projet."),
    ("passed", "réussie"),
    ("failed", "en échec"),
    ("cannot be evaluated", "impossible à évaluer"),
    ("nothing to run", "rien à exécuter"),
    ("not run", "non exécutée"),
    ("severity", "sévérité"),
    ("declared at", "déclarée à"),
    ("Diagnostics", "Diagnostics"),
    ("Severity", "Sévérité"),
    ("Message", "Message"),
    ("Where", "Où"),
    ("error", "erreur"),
    ("warning", "avertissement"),
    ("info", "information"),
    ("Open in the playground", "Ouvrir dans le bac à sable"),
    ("Move by hand", "Déplacer à la main"),
    ("Back to the diagram", "Revenir au diagramme"),
    (
        "Drag the nodes and the frames; right click on an edge to add or remove a bend.",
        "Glissez les nœuds et les cadres ; clic droit sur une flèche pour ajouter ou retirer un coude.",
    ),
    ("As a graph", "En graphe"),
    ("Drawing…", "Dessin en cours…"),
    ("Nodes", "Nœuds"),
    ("Resource", "Ressource"),
    ("Kind", "Genre"),
    ("Frame", "Cadre"),
    ("Edges", "Arêtes"),
    ("From", "De"),
    ("To", "Vers"),
    ("Ports", "Ports"),
    ("Port", "Port"),
    ("Layers", "Couches"),
    ("Carries", "Transporte"),
    ("Through", "Via"),
    ("or", "ou"),
    ("virtual", "virtuel"),
    ("Open questions", "Questions ouvertes"),
    ("Contains", "Contient"),
    ("Members", "Membres"),
    ("Runs on it", "Tourne dessus"),
    ("Runs here", "Tourne ici"),
    ("Owns", "Responsable de"),
    ("Outgoing links", "Liens sortants"),
    ("Incoming links", "Liens entrants"),
    ("deduced", "déduit"),
    ("Depends on", "Dépend de"),
    ("Each of these alone, failing, makes it unavailable.", "Chacun d'eux, seul, en panne, la rend indisponible."),
    ("Shown in", "Visible dans"),
    ("Declared at", "Déclarée à"),
    ("changed on", "modifiée le"),
    ("by", "par"),
    ("Cannot draw the diagram:", "Impossible de dessiner le diagramme :"),
    ("help", "aide"),
    ("Graphviz for the browser could not be loaded.", "Graphviz pour le navigateur n'a pas pu être chargé."),
    // The API page.
    (
        "The model of the project as JSON files, static, beside these pages: for scripts, dashboards and agents. Read them with <code>fetch</code> from a page, <code>curl</code> from a script, or as files in the deployed folder. The model is read only: writing is editing the sources and going through Git.",
        "Le modèle du projet en fichiers JSON, statiques, à côté de ces pages : pour les scripts, les tableaux de bord et les agents. À lire avec <code>fetch</code> depuis une page, <code>curl</code> depuis un script, ou comme fichiers dans le dossier déployé. Le modèle est en lecture seule : écrire, c'est modifier les sources et passer par Git.",
    ),
    (
        "Format <code>cadastre-model</code>, version <b>{version}</b>: within a version a field is added, never removed nor renamed. Every resource is designated by its qualified name (<code>{example}</code>).",
        "Format <code>cadastre-model</code>, version <b>{version}</b> : dans une version, un champ s'ajoute, jamais retiré ni renommé. Chaque ressource est désignée par son nom qualifié (<code>{example}</code>).",
    ),
    ("The files", "Les fichiers"),
    ("File", "Fichier"),
    ("What it holds", "Ce qu'il contient"),
    ("Example", "Exemple"),
    (
        "the project: its name, counts by kind, views, checks and their results, modules, files, diagnostics",
        "le projet : son nom, les comptes par genre, les vues, les vérifications et leurs résultats, les modules, les fichiers, les diagnostics",
    ),
    (
        "every resource as its short record: id, kind, name, label, owner, operator, site, system, incomplete, missing, declared",
        "chaque ressource en fiche courte : id, kind, name, label, owner, operator, site, system, incomplete, missing, declared",
    ),
    (
        "the full record of a resource: the short record, then virtual, description, parent, path, module, attributes (every key written), references (each reference key resolved to qualified names), children, members, hosts (what runs on it), runs_here (what runs on what it contains), failures (the impact analysis), questions, outgoing and incoming links (with, port, layers, carries, through, through_steps, through_deduced, attributes, declared)",
        "la fiche complète d'une ressource : la fiche courte, puis virtual, description, parent, path, module, attributes (chaque clé écrite), references (chaque clé de référence résolue en noms qualifiés), children, members, hosts (ce qui tourne dessus), runs_here (ce qui tourne sur ce qu'elle contient), failures (l'analyse d'impact), questions, les liens outgoing et incoming (with, port, layers, carries, through, through_steps, through_deduced, attributes, declared)",
    ),
    (
        "every link, both ends named: source, target, id, name, port, layers, carries, through, attributes, declared",
        "chaque lien, ses deux bouts nommés : source, target, id, name, port, layers, carries, through, attributes, declared",
    ),
    (
        "a view evaluated: name, title, description, formats, declared, then nodes (id, kind, label, frame), frames (id, title, resource, in), edges (source, target, relation, ports, layers, carries, through, through_steps, step, links, exchange, reversed), diagnostics, and without_keys in the site of an audience (the keys taken out of its columns and labels); absent while the project has errors",
        "une vue évaluée : name, title, description, formats, declared, puis nodes (id, kind, label, frame), frames (id, title, resource, in), edges (source, target, relation, ports, layers, carries, through, through_steps, step, links, exchange, reversed), diagnostics, et without_keys dans le site d'une audience (les clés retirées de ses colonnes et étiquettes) ; absente tant que le projet a des erreurs",
    ),
    (
        "the checks and their results: name, severity, message, declared, result (passed, failed, cannot be evaluated, nothing to run, not run), summary, selected, failing (item, declared)",
        "les vérifications et leurs résultats : name, severity, message, declared, result (passed, failed, cannot be evaluated, nothing to run, not run), summary, selected, failing (item, declared)",
    ),
    (
        "the index of the search of these pages: id, kind, label, words",
        "l'index de la recherche de ces pages : id, kind, label, words",
    ),
    (
        "the diagram of a view, when laid out at build time",
        "le diagramme d'une vue, quand il est mis en page à la génération",
    ),
    (
        "where to start: what the API holds, a link to each file, and the templates of the others (resources/{id}.json)",
        "le point de départ : ce que contient l'API, un lien vers chaque fichier, et les modèles des autres (resources/{id}.json)",
    ),
    (
        "the schema of the project: each kind with its parents and keys (type, required, list, declared by the language or the project), the keys of every resource, of the links and of each layer, the groups of kinds",
        "le schéma du projet : chaque type avec ses parents et ses clés (type, obligatoire, liste, déclarée par le langage ou par le projet), les clés de toute ressource, des liens et de chaque couche, les groupes de types",
    ),
    (
        "every kind, with the kind it is like and its number of resources",
        "chaque type, avec le type intégré dont il dérive (like) et son nombre de ressources",
    ),
    ("the resources of a kind, as short records", "les ressources d'un type, en fiches courtes"),
    ("a link, by its identifier: the record of links.json", "un lien, par son identifiant : la fiche de links.json"),
    (
        "every view as declared: name, title, description, group, formats, declared",
        "chaque vue telle que déclarée : name, title, description, group, formats, declared",
    ),
    ("Navigating", "Naviguer"),
    ("A first script", "Un premier script"),
    (
        "how to read this API, for an AI agent or a script: the rules, the files, the tasks, the network path between two resources",
        "comment lire cette API, pour un agent d'IA ou un script : les règles, les fichiers, les tâches, le chemin réseau entre deux ressources",
    ),
    (
        "The lists carry the keys of each resource, so a filter reads one file. More in JavaScript, Python and jq: <a href=\"https://github.com/Jbbouille/cadastre/blob/master/docs/api.md#using-it\">docs/api.md</a>.",
        "Les listes portent les clés de chaque ressource : un filtre ne lit qu'un fichier. D'autres exemples en JavaScript, Python et jq : <a href=\"https://github.com/Jbbouille/cadastre/blob/master/docs/api.md#using-it\">docs/api.md</a>.",
    ),
    (
        "Start from <a href=\"api/index.json\">api/index.json</a> and follow the links: the records carry a block <code>_links</code> beside their fields, each <code>href</code> relative to the file it is in, leading to the records it names (a resource to its parent, its kind, its links, the resources of its references), so that no path is built by hand.",
        "Partir de <a href=\"api/index.json\">api/index.json</a> et suivre les liens : les fiches portent un bloc <code>_links</code> à côté de leurs champs, chaque <code>href</code> relatif au fichier où il se trouve, menant aux fiches qu'elle nomme (une ressource à son parent, son type, ses liens, aux ressources de ses références), sans construire aucun chemin à la main.",
    ),
    ("The same model elsewhere", "Le même modèle ailleurs"),
    ("the whole model in one file.", "tout le modèle en un fichier."),
    (
        "the same records for an agent, through the Model Context Protocol.",
        "les mêmes fiches pour un agent, par le Model Context Protocol.",
    ),
    (
        "these paths computed at each request from the files on disk.",
        "ces chemins calculés à chaque requête depuis les fichiers sur disque.",
    ),
    // The diagrams.
    ("Legend", "Légende"),
    ("with the same exchanges:", "aux mêmes échanges :"),
    (
        "(one edge for the {n} {kind} of the box of {name}: each has this exchange)",
        "(une arête pour les {n} {kind} de la boîte de {name} : chacun a cet échange)",
    ),
    ("(drawn here for the exchanges of this frame)", "(dessiné ici pour les échanges de ce cadre)"),
    ("(drawn here for the exchanges of this frame; {where})", "(dessiné ici pour les échanges de ce cadre ; {where})"),
    ("at the root of the view", "à la racine de la vue"),
    ("in {frame}", "dans {frame}"),
    ("data: {source} → {target} (push, sent)", "données : {source} → {target} (push, envoyées)"),
    ("data: {target} → {source} (pull, fetched)", "données : {target} → {source} (pull, récupérées)"),
    ("data: {source} ↔ {target} (both ways)", "données : {source} ↔ {target} (dans les deux sens)"),
    ("data: direction not stated (no exchange)", "données : sens non précisé (pas d'exchange)"),
];

// ---------------------------------------------------------------------------
// The diagnostics: translated when shown, by templates.
// ---------------------------------------------------------------------------

impl Language {
    /// A diagnostic message or help in this language: the English is matched against the
    /// templates of the catalogue (`{}` standing for a name, a value, a list), the French
    /// template filled with what was matched, each matched part translated in turn (a summary
    /// inside a message). A message no template matches stays as it is.
    pub fn message(self, text: &str) -> String {
        match self {
            Self::En => text.to_owned(),
            Self::Fr => translate(text, fr_templates(), 3),
        }
    }
}

/// A template compiled: its regex over the English, the French with `{1}`, `{2}`… for the parts.
struct Template {
    english: regex_lite::Regex,
    french: &'static str,
}

fn fr_templates() -> &'static [Template] {
    static TEMPLATES: std::sync::OnceLock<Vec<Template>> = std::sync::OnceLock::new();
    TEMPLATES.get_or_init(|| {
        let mut templates: Vec<(&str, &str)> = FR_MESSAGES.to_vec();
        // The most specific first: the templates with the most literal text.
        let literal = |t: &str| t.len() - t.matches('{').count() * 2;
        templates.sort_by_key(|(en, _)| std::cmp::Reverse(literal(en)));
        templates.into_iter().map(|(en, fr)| Template { english: template_regex(en), french: fr }).collect()
    })
}

/// The regex of an English template: its literal parts escaped, each `{}` or `{name}` a part
/// matched; braces around anything else (`{ reply }`) are literal.
fn template_regex(template: &str) -> regex_lite::Regex {
    let mut pattern = String::from("(?s)^");
    let mut rest = template;
    let mut parts = 0;
    while let Some(start) = rest.find('{') {
        let Some(close) = rest[start..].find('}') else { break };
        let end = start + close + 1;
        let inside = &rest[start + 1..end - 1];
        if !inside.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
            // A literal brace: kept, the search goes on after it.
            pattern.push_str(&regex_lite::escape(&rest[..end]));
            rest = &rest[end..];
            continue;
        }
        pattern.push_str(&regex_lite::escape(&rest[..start]));
        pattern.push_str("(.+?)");
        parts += 1;
        rest = &rest[end..];
    }
    pattern.push_str(&regex_lite::escape(rest));
    pattern.push('$');
    // The last part takes what is left (a list, a reason, or nothing), the others the shortest
    // text.
    if parts > 0 && rest.is_empty() {
        let at = pattern.rfind("(.+?)").expect("a part");
        pattern.replace_range(at..at + 5, "(.*)");
    }
    regex_lite::Regex::new(&pattern).expect("a valid template")
}

fn translate(text: &str, templates: &[Template], depth: usize) -> String {
    if depth == 0 {
        return text.to_owned();
    }
    for template in templates {
        let Some(captures) = template.english.captures(text) else { continue };
        let mut out = template.french.to_owned();
        for (i, part) in captures.iter().skip(1).enumerate() {
            let part = part.map_or("", |m| m.as_str());
            out = out.replace(&format!("{{{}}}", i + 1), &translate(part, templates, depth - 1));
        }
        return out;
    }
    text.to_owned()
}

/// The French of the diagnostics: the English template, as the compiler writes it, then the
/// French, its parts numbered in the order of the English.
const FR_MESSAGES: &[(&str, &str)] = &[
    // The checks of the project (rules).
    ("check {} failed: {}", "vérification {1} en échec : {2}"),
    ("{} selected, none expected: {}", "{1} sélectionné(s), aucun attendu : {2}"),
    ("{} selected, none expected", "{1} sélectionné(s), aucun attendu"),
    ("{} selected, at least one expected", "{1} sélectionné(s), au moins un attendu"),
    ("{} selected, expected count {} {}", "{1} sélectionné(s), nombre attendu {2} {3}"),
    ("{} selected, all meet the expectation", "{1} sélectionné(s), tous conformes à l'attente"),
    ("{} of {} {} do not meet the expectation: {}", "{1} sur {2} {3} ne sont pas conformes à l'attente : {4}"),
    ("{} of {} {} does not meet the expectation: {}", "{1} sur {2} {3} n'est pas conforme à l'attente : {4}"),
    ("{} of {} {} do not meet the expectation", "{1} sur {2} {3} ne sont pas conformes à l'attente"),
    ("{} of {} {} does not meet the expectation", "{1} sur {2} {3} n'est pas conforme à l'attente"),
    ("no node", "aucun nœud"),
    ("no edge", "aucune arête"),
    ("{} node", "{1} nœud"),
    ("{} nodes", "{1} nœuds"),
    ("{} edge", "{1} arête"),
    ("{} edges", "{1} arêtes"),
    ("nodes", "nœuds"),
    ("edges", "arêtes"),
    ("node", "nœud"),
    ("edge", "arête"),
    ("{}, … ({} more)", "{1}, … ({2} de plus)"),
    // The registry (check.rs).
    ("unknown resource kind: {}", "genre de ressource inconnu : {1}"),
    ("did you mean `{}`?", "vouliez-vous dire `{1}` ?"),
    ("only a machine can be virtual: {} {}", "seule une machine peut être virtuelle : {1} {2}"),
    ("virtual: {}", "virtuel : {1}"),
    ("a virtual machine is in no rack: {} {}", "une machine virtuelle n'est dans aucune baie : {1} {2}"),
    (
        "its host is given by `on:`, the rack is that of the host",
        "son hôte est donné par `on:`, la baie est celle de l'hôte",
    ),
    ("only a virtual machine runs on a host: {} {}", "seule une machine virtuelle tourne sur un hôte : {1} {2}"),
    ("declare it `virtual {} {}`", "déclarez-la `virtual {1} {2}`"),
    (
        "approximate placement: {} {} {} (expected parent: {})",
        "placement approximatif : {1} {2} {3} (parent attendu : {4})",
    ),
    ("at the root", "à la racine"),
    ("in a {}", "dans un {1}"),
    ("{} {} cannot be placed in {} {}", "{1} {2} ne peut pas être placé dans {3} {4}"),
    ("parent of {}: {}", "parent de {1} : {2}"),
    ("invalid schedule: {}", "planification invalide : {1}"),
    (
        "a cron expression: minute hour day-of-month month day-of-week, \"0 3 * * *\" every day at 03:00",
        "une expression cron : minute heure jour-du-mois mois jour-de-semaine, \"0 3 * * *\" chaque jour à 03:00",
    ),
    ("{} {}: schedule in free text, \"{}\"", "{1} {2} : planification en texte libre, \"{3}\""),
    (
        "write it as a cron expression, checked and shown in plain words: \"0 3 * * *\"",
        "écrivez-la en expression cron, vérifiée et montrée en clair : \"0 3 * * *\"",
    ),
    ("vip {}: neither ip nor host", "vip {1} : ni ip ni host"),
    ("{} {}: missing attribute {}", "{1} {2} : attribut {3} manquant"),
    ("a flow cannot start from a {}", "un flux ne peut pas partir d'un {1}"),
    ("link {} -> {}: missing attribute {}", "lien {1} -> {2} : attribut {3} manquant"),
    ("channel {} belongs neither to {} nor to {}", "le canal {1} n'appartient ni à {2} ni à {3}"),
    ("link declared twice: {} -> {}{}", "lien déclaré deux fois : {1} -> {2}{3}"),
    ("declare the link once, with all its layers", "déclarez le lien une fois, avec toutes ses couches"),
    (
        "redundant link without port: {} -> {} is also declared with a port",
        "lien redondant sans port : {1} -> {2} est aussi déclaré avec un port",
    ),
    (
        "{} is not on the path of the cabling between {} and {}",
        "{1} n'est pas sur le chemin du câblage entre {2} et {3}",
    ),
    ("the cabling goes through {}", "le câblage passe par {1}"),
    (
        "{} {} is in {}, where neither end of the flow is ({})",
        "{1} {2} est dans {3}, où n'est aucun bout du flux ({4})",
    ),
    (
        "a traversed device is on the way: in the site of the source or of the target",
        "un équipement traversé est sur le chemin : dans le site de la source ou de la cible",
    ),
    ("subnets {} ({}) and {} ({}) overlap", "les sous-réseaux {1} ({2}) et {3} ({4}) se chevauchent"),
    ("{} {}: no owner, neither written nor inherited", "{1} {2} : pas de responsable, ni écrit ni hérité"),
    ("both ends of {} are the same", "les deux bouts de {1} sont les mêmes"),
    ("{} is outside the CIDR of subnet {}", "{1} est hors du CIDR du sous-réseau {2}"),
    ("{} is used twice in subnet {}", "{1} est utilisé deux fois dans le sous-réseau {2}"),
    ("{} is in site {} but its rack {} is in {}", "{1} est dans le site {2} mais sa baie {3} est dans {4}"),
    ("{} is cabled to several peers: {}", "{1} est câblé à plusieurs voisins : {2}"),
    ("{} expects a string or a list of strings", "{1} attend une chaîne ou une liste de chaînes"),
    ("{} expects {}, {} given", "{1} attend {2}, {3} donné(s)"),
    ("exactly {} values", "exactement {1} valeurs"),
    ("one value", "une valeur"),
    ("invalid value for {}: {} ({} expected)", "valeur invalide pour {1} : {2} ({3} attendu)"),
    ("invalid value for {}: {}", "valeur invalide pour {1} : {2}"),
    ("did you mean `{}`? possible values: {}", "vouliez-vous dire `{1}` ? valeurs possibles : {2}"),
    ("possible values: {}", "valeurs possibles : {1}"),
    ("a string matching \"{}\" as a whole", "une chaîne correspondant à \"{1}\" en entier"),
    ("{} holds {}: {}", "{1} contient {2} : {3}"),
    ("a password", "un mot de passe"),
    ("a token", "un jeton"),
    (
        "the registry is versioned and read by everyone: keep secrets in a vault, a user name at most in the URL",
        "le registre est versionné et lu par tous : gardez les secrets dans un coffre, au plus un nom d'utilisateur dans l'URL",
    ),
    (
        "an SPDX expression: `\"MIT\"`, `\"MIT OR Apache-2.0\"`, `\"LicenseRef-<name>\"` for another license",
        "une expression SPDX : `\"MIT\"`, `\"MIT OR Apache-2.0\"`, `\"LicenseRef-<nom>\"` pour une autre licence",
    ),
    ("participant {} stands for no resource", "le participant {1} ne représente aucune ressource"),
    (
        "its members: ends of flows, or clusters standing for their servers",
        "ses membres : des bouts de flux, ou des clusters représentant leurs serveurs",
    ),
    ("unknown flag of a step: {}", "marqueur d'étape inconnu : {1}"),
    ("flags: {}", "marqueurs : {1}"),
    ("unknown key of a step: {}", "clé d'étape inconnue : {1}"),
    (
        "label, note: the other keys belong to the link of the step",
        "label, note : les autres clés appartiennent au lien de l'étape",
    ),
    ("several links {} for this step", "plusieurs liens {1} pour cette étape"),
    (
        "give the port or the layer of the step: `step a -> b : https [flow]`",
        "donnez le port ou la couche de l'étape : `step a -> b : https [flow]`",
    ),
    ("no link {} for this step", "aucun lien {1} pour cette étape"),
    ("no links {} for this step", "aucun lien {1} pour cette étape"),
    (
        "a reply is the answer to a call: the link declared from the target to the source",
        "une réponse répond à un appel : le lien déclaré de la cible vers la source",
    ),
    (
        "a step is a link of the registry: declare it, or mark the answer to a call `{ reply }`",
        "une étape est un lien du registre : déclarez-le, ou marquez la réponse à un appel `{ reply }`",
    ),
    ("dangling reference: {}", "référence pendante : {1}"),
    ("failing lists the resources failing together", "failing liste les ressources qui tombent ensemble"),
    ("failing lists names of resources, not {}", "failing liste des noms de ressources, pas {1}"),
    ("{} lists the data the edges show", "{1} liste les données que les arêtes montrent"),
    ("{} lists names of data, not {}", "{1} liste des noms de données, pas {2}"),
    ("orientation is replaced by arrows and placement", "orientation est remplacé par arrows et placement"),
    ("{} is a {} and contains nothing that fails", "{1} ({2}) ne contient rien qui puisse tomber"),
    ("{} is a {}, {} expected", "{1} est un {2}, {3} attendu"),
    ("ambiguous name: {} ({} expected)", "nom ambigu : {1} ({2} attendu)"),
    (
        "candidates: {}; use a more qualified name, for instance {}",
        "candidats : {1} ; utilisez un nom plus qualifié, par exemple {2}",
    ),
    ("unknown attribute: {}", "attribut inconnu : {1}"),
    ("{}: a list cannot contain a list", "{1} : une liste ne peut pas contenir une liste"),
    ("attribute {} written twice", "attribut {1} écrit deux fois"),
    ("a {} does not select members: only a pool does", "un {1} ne sélectionne pas de membres : seul un pool le fait"),
    ("unknown kind: {}", "genre inconnu : {1}"),
    ("a pool holds what `on` designates, not a {}", "un pool contient ce que `on` désigne, pas un {1}"),
    ("server, cluster, pool, fleet, subnet or vpc", "server, cluster, pool, fleet, subnet ou vpc"),
    (
        "`{}` depends on the pools: a pool cannot select by it",
        "`{1}` dépend des pools : un pool ne peut pas sélectionner par lui",
    ),
    ("pool {} selects nothing", "le pool {1} ne sélectionne rien"),
    ("{} runs on itself: {}", "{1} tourne sur lui-même : {2}"),
    ("host {} is served by two virtual IPs: {} and {}", "l'hôte {1} est servi par deux IP virtuelles : {2} et {3}"),
    ("host {} written twice", "hôte {1} écrit deux fois"),
    ("{} is the address of two virtual IPs", "{1} est l'adresse de deux IP virtuelles"),
    // The schema (declare.rs).
    ("{} of {} written twice", "{1} de {2} écrit deux fois"),
    ("{} is a group of kinds, not a kind", "{1} est un groupe de genres, pas un genre"),
    (
        "kind {}: a kind of the project is like a built-in one",
        "genre {1} : un genre du projet est comme (`like`) un genre intégré",
    ),
    (
        "the keys of the links: `link { … }`, or of a layer: `layer flow { … }`",
        "les clés des liens : `link { … }`, ou d'une couche : `layer flow { … }`",
    ),
    (
        "name the built-in kind it behaves as: `like: device`",
        "nommez le genre intégré dont il se comporte : `like: device`",
    ),
    ("like: {} is not a built-in kind", "like : {1} n'est pas un genre intégré"),
    ("parents: a kind, or kinds separated by `|`", "parents : un genre, ou des genres séparés par `|`"),
    ("the parents of a kind are written `parents:`", "les parents d'un genre s'écrivent `parents:`"),
    (
        "`parent:` places a resource; `kind printer { like: device, parents: site | subnet }`",
        "`parent:` place une ressource ; `kind printer { like: device, parents: site | subnet }`",
    ),
    ("{}: the {} of a built-in kind does not change", "{1} : {2} d'un genre intégré ne change pas"),
    (
        "declare a kind of the project: `kind printer { like: device, parents: … }`",
        "déclarez un genre du projet : `kind printer { like: device, parents: … }`",
    ),
    ("key {} of {} declared twice", "clé {1} de {2} déclarée deux fois"),
    ("{} is now a built-in key of {}", "{1} est maintenant une clé intégrée de {2}"),
    (
        "remove its declaration: the built-in one has the same type",
        "retirez sa déclaration : la clé intégrée a le même type",
    ),
    ("{} is already a key of {}", "{1} est déjà une clé de {2}"),
    ("its type: {}", "son type : {1}"),
    ("{} is already a key of the links", "{1} est déjà une clé des liens"),
    ("{}: a key of the kinds, not of the links", "{1} : une clé des genres, pas des liens"),
    ("group {} declared twice", "groupe {1} déclaré deux fois"),
    ("{} is already {}", "{1} est déjà {2}"),
    ("a kind", "un genre"),
    ("a group", "un groupe"),
    ("group {}: its members make a cycle ({} → {})", "groupe {1} : ses membres forment un cycle ({2} → {3})"),
    ("unknown type: {}", "type inconnu : {1}"),
    (
        "did you mean `{}`? or `ref({})`, or a list of values: `a | b`",
        "vouliez-vous dire `{1}` ? ou `ref({2})`, ou une liste de valeurs : `a | b`",
    ),
    (
        "{}, ref(<kind>), pattern(\"…\"), or a list of values: `a | b`",
        "{1}, ref(<genre>), pattern(\"…\"), ou une liste de valeurs : `a | b`",
    ),
    ("invalid pattern: {}", "motif invalide : {1}"),
    // The files (lower.rs, source.rs).
    (
        "a process cannot be declared in a plan file (.cav)",
        "un processus ne peut pas être déclaré dans un fichier de plans (.cav)",
    ),
    (
        "declare it in a .ca file, beside the links of its steps",
        "déclarez-le dans un fichier .ca, à côté des liens de ses étapes",
    ),
    (
        "a kind cannot be declared in a plan file (.cav, .cac)",
        "un genre ne peut pas être déclaré dans un fichier de plans (.cav, .cac)",
    ),
    (
        "declare the schema in a .ca file, such as schema.ca",
        "déclarez le schéma dans un fichier .ca, par exemple schema.ca",
    ),
    (
        "a resource or a link cannot be declared in a plan file (.cav)",
        "une ressource ou un lien ne peut pas être déclaré dans un fichier de plans (.cav)",
    ),
    ("declare facts in a .ca file", "déclarez les faits dans un fichier .ca"),
    (
        "a view or a style cannot be declared in a registry file (.ca)",
        "une vue ou un style ne peut pas être déclaré dans un fichier de registre (.ca)",
    ),
    ("declare plans in a .cav file", "déclarez les plans dans un fichier .cav"),
    (
        "a view or a style cannot be declared in a checks file (.cac)",
        "une vue ou un style ne peut pas être déclaré dans un fichier de vérifications (.cac)",
    ),
    (
        "a .cac file holds checks only: declare views and styles in a .cav file",
        "un fichier .cac ne contient que des vérifications : déclarez les vues et les styles dans un fichier .cav",
    ),
    ("a check belongs in a checks file (.cac)", "une vérification va dans un fichier de vérifications (.cac)"),
    (
        "the checks are the tests of the project: move it to a .cac file, such as checks.cac",
        "les vérifications sont les tests du projet : déplacez-la dans un fichier .cac, par exemple checks.cac",
    ),
    ("invalid syntax: `{}` expected", "syntaxe invalide : `{1}` attendu"),
    ("invalid syntax: `{}`", "syntaxe invalide : `{1}`"),
    ("for_each expects lists of {} values: {}", "for_each attend des listes de {1} valeurs : {2}"),
    ("a link without its source must be inside a resource", "un lien sans sa source doit être dans une ressource"),
    ("write `source -> target` at the root level", "écrivez `source -> cible` au niveau racine"),
    ("CSV file not found: {}", "fichier CSV introuvable : {1}"),
    (
        "a path relative to this file, of a .csv file of the project",
        "un chemin relatif à ce fichier, d'un fichier .csv du projet",
    ),
    ("{} has no column {}", "{1} n'a pas de colonne {2}"),
    ("its columns: {}", "ses colonnes : {1}"),
    ("unknown variable: ${}", "variable inconnue : ${1}"),
    (
        "a variable is declared by a `for_each` enclosing it",
        "une variable est déclarée par un `for_each` qui l'englobe",
    ),
    ("this file is not valid UTF-8", "ce fichier n'est pas en UTF-8 valide"),
    (
        "Cadastre files are UTF-8: convert it, for example with `iconv -f latin1 -t utf-8`",
        "les fichiers Cadastre sont en UTF-8 : convertissez-le, par exemple avec `iconv -f latin1 -t utf-8`",
    ),
    // Placement (place.rs, project.rs).
    ("{} {} is already placed in {} {} by nesting", "{1} {2} est déjà placé dans {3} {4} par imbrication"),
    (
        "write `parent:` on a resource declared at the root, or nest it, not both",
        "écrivez `parent:` sur une ressource déclarée à la racine, ou imbriquez-la, pas les deux",
    ),
    ("a {} is placed at the root: it has no parent", "un {1} se place à la racine : il n'a pas de parent"),
    ("{} cannot be placed in itself", "{1} ne peut pas être placé dans lui-même"),
    ("ambiguous parent: {} ({})", "parent ambigu : {1} ({2})"),
    ("{} cannot be placed in {} {}", "{1} ne peut pas être placé dans {2} {3}"),
    ("unknown parent: {}", "parent inconnu : {1}"),
    (
        "qualified name declared twice: {}, in {} and in {}",
        "nom qualifié déclaré deux fois : {1}, dans {2} et dans {3}",
    ),
    ("qualified name declared twice: {}", "nom qualifié déclaré deux fois : {1}"),
    ("module {}", "le module {1}"),
    ("the project", "le projet"),
    // The plans (plan.rs, view.rs, project.rs).
    ("check {} has several expect clauses", "la vérification {1} a plusieurs clauses expect"),
    ("{} {} has several select clauses", "{1} {2} a plusieurs clauses select"),
    ("view {} has several render clauses", "la vue {1} a plusieurs clauses render"),
    (
        "view {}: this style rule applies to nothing in the view",
        "vue {1} : cette règle de style ne s'applique à rien dans la vue",
    ),
    (
        "put them on adjacent levels, or group the view so that they are not in the same frame",
        "mettez-les sur des niveaux adjacents, ou groupez la vue pour qu'ils ne soient pas dans le même cadre",
    ),
    (
        "view {}: render sequence draws the steps of a process",
        "vue {1} : render sequence dessine les étapes d'un processus",
    ),
    ("select one: `edges process(orders)`", "sélectionnez-en un : `edges process(orders)`"),
    (
        "view {}: render traversal draws the steps of a process, or a path between two resources",
        "vue {1} : render traversal dessine les étapes d'un processus, ou un chemin entre deux ressources",
    ),
    (
        "select one: `edges process(orders)`, `edges path(proxy, esx02)`",
        "sélectionnez-en un : `edges process(orders)`, `edges path(proxy, esx02)`",
    ),
    ("view {}: {} does not apply with layout: elk", "vue {1} : {2} ne s'applique pas avec layout: elk"),
    (
        "ELK routes the edges orthogonally, their labels on them",
        "ELK route les arêtes orthogonalement, leurs étiquettes dessus",
    ),
    ("laid out by Graphviz instead", "mis en page par Graphviz à la place"),
    (
        "view {}: layout: elk needs a compiler built with the `elk` feature",
        "vue {1} : layout: elk demande un compilateur construit avec la fonctionnalité `elk`",
    ),
    ("several project style blocks", "plusieurs blocs de style du projet"),
    (
        "keep a single root-level style block: file order has no meaning, so the cascade would be undefined",
        "gardez un seul bloc de style à la racine : l'ordre des fichiers n'a pas de sens, la cascade serait indéfinie",
    ),
    ("view {} declared twice", "vue {1} déclarée deux fois"),
    ("check {} declared twice", "vérification {1} déclarée deux fois"),
    ("check {} selects nothing", "la vérification {1} ne sélectionne rien"),
    (
        "select nodes (`select app where …`), edges (`edges [flow] where …`), or both",
        "sélectionnez des nœuds (`select app where …`), des arêtes (`edges [flow] where …`), ou les deux",
    ),
    ("check {} has no expect clause", "la vérification {1} n'a pas de clause expect"),
    ("expectations: {}", "attentes : {1}"),
    ("{} is a quoted text", "{1} est un texte entre guillemets"),
    ("{}: \"…\"", "{1} : \"…\""),
    ("view {} has no select clause", "la vue {1} n'a pas de clause select"),
    ("view {} has no title: its readers see its name", "la vue {1} n'a pas de titre : ses lecteurs voient son nom"),
    (
        "`title: \"Application flows\"`, and a `description` saying what the view shows",
        "`title: \"Flux applicatifs\"`, et une `description` disant ce que la vue montre",
    ),
    (
        "a participant stands for its members in the steps of a process",
        "un participant représente ses membres dans les étapes d'un processus",
    ),
    (
        "select the members (`select server`), or the process (`select process`)",
        "sélectionnez les membres (`select server`), ou le processus (`select process`)",
    ),
    ("{} is both selected and used in group-by", "{1} est à la fois sélectionné et utilisé dans group-by"),
    ("unknown edges option: {}: {}", "option d'edges inconnue : {1} : {2}"),
    ("edges options: {}", "options d'edges : {1}"),
    ("zone {} declared twice", "zone {1} déclarée deux fois"),
    ("the zone a zone is drawn in is written `in:`", "la zone dans laquelle une zone est dessinée s'écrit `in:`"),
    ("`zone sap [site-east] { in: hostco }`", "`zone sap [site-east] { in: hostco }`"),
    (
        "only `stack` groups items in levels: `stack: [[a, b], c]`",
        "seul `stack` groupe des éléments en niveaux : `stack: [[a, b], c]`",
    ),
    ("invalid column: {}", "colonne invalide : {1}"),
    (
        "a key, a pseudo-attribute or a path, its count, then its header: `ip`, \"on.ancestor(site) as Site\", \"count(on) as Servers\"",
        "une clé, un pseudo-attribut ou un chemin, son compte, puis son titre : `ip`, \"on.ancestor(site) as Site\", \"count(on) as Serveurs\"",
    ),
    (
        "`nodes`, `edges`, or a row per item of a path: \"each(on)\"",
        "`nodes`, `edges`, ou une ligne par élément d'un chemin : \"each(on)\"",
    ),
    ("view {}: {} and {} in {}: on the same units", "vue {1} : {2} et {3} dans {4} : sur les mêmes unités"),
    ("● the end that opens the connection", "● l'extrémité qui ouvre la connexion"),
    ("Planned", "Prévu"),
    ("Decommissioned", "Décommissionné"),
    ("{} is in service, {} {}, decommissioned", "{1} est en service, {2} {3}, décommissionné"),
    (
        "withdraw it too (`status: decommissioned`), or move it",
        "retirez-le aussi (`status: decommissioned`), ou déplacez-le",
    ),
    ("the link {} -> {} is in service, {} decommissioned", "le lien {1} -> {2} est en service, {3} décommissionné"),
    (
        "withdraw the link too (`status: decommissioned`), or remove it",
        "retirez aussi le lien (`status: decommissioned`), ou supprimez-le",
    ),
    (
        "view {}: {} in {}: units {} to {} beyond the {} units of the rack",
        "vue {1} : {2} dans {3} : unités {4} à {5} au-delà des {6} unités de la baie",
    ),
    (
        "`u` is the lowest unit of a device, from 1 at the bottom, `height` its number of units",
        "`u` est l'unité la plus basse d'un équipement, à partir de 1 en bas, `height` son nombre d'unités",
    ),
    (
        "`list`, `count`, or a number of merged links from 2 on",
        "`list`, `count`, ou un nombre de liens fusionnés à partir de 2",
    ),
    (
        "a number of characters, such as 40, or `values` for one value per line",
        "un nombre de caractères, par exemple 40, ou `values` pour une valeur par ligne",
    ),
    ("a number", "un nombre"),
    ("zone {}: {} is not a zone of the view", "zone {1} : {2} n'est pas une zone de la vue"),
    ("zone {}: its parents make a cycle ({} → {})", "zone {1} : ses parents forment un cycle ({2} → {3})"),
    ("no link carries the layer {}", "aucun lien ne porte la couche {1}"),
    ("lift cannot be nested", "lift ne peut pas être imbriqué"),
    ("lift requires a `via` path", "lift demande un chemin `via`"),
    ("invalid lift option: {}", "option de lift invalide : {1}"),
    ("invalid follow option: {}", "option de follow invalide : {1}"),
    ("options: {}", "options : {1}"),
    ("{} compares a count to {}, not a number", "{1} compare un nombre d'éléments à {2}, pas un nombre"),
    ("`count(on) >= 2`", "`count(on) >= 2`"),
    ("two paths are compared on an edge only", "deux chemins ne se comparent que sur une arête"),
    (
        "compare the ends of edges: `edges [flow] where source.owner = target.owner`",
        "comparez les bouts des arêtes : `edges [flow] where source.owner = target.owner`",
    ),
    (
        "a path on the right of a comparison starts with source or target",
        "un chemin à droite d'une comparaison commence par source ou target",
    ),
    ("`source.ancestor(system) != target.ancestor(system)`", "`source.ancestor(system) != target.ancestor(system)`"),
    (
        "{} is neither a number nor a version: it cannot be compared in order",
        "{1} n'est ni un nombre ni une version : il ne se compare pas en ordre",
    ),
    (
        "`<`, `<=`, `>`, `>=` compare numbers and versions; compare others with `=`, `!=` or `in`",
        "`<`, `<=`, `>`, `>=` comparent des nombres et des versions ; comparez le reste avec `=`, `!=` ou `in`",
    ),
    ("{} cannot be compared in order: {}", "{1} ne se compare pas en ordre : {2}"),
    ("{} is not a key of {}", "{1} n'est pas une clé de {2}"),
    // The names checked by the plans, each with its gender.
    ("unknown key: {}", "clé inconnue : {1}"),
    ("unknown format: {}", "format inconnu : {1}"),
    ("unknown function: {}", "fonction inconnue : {1}"),
    ("the link name {} is given twice", "le nom de lien {1} est donné deux fois"),
    (
        "a name designates one link: a step of a process, a filter",
        "un nom désigne un seul lien : une étape de processus, un filtre",
    ),
    ("no link named {}", "aucun lien nommé {1}"),
    (
        "a step names a link (`step F-042`, the link written `-> db as F-042`), goes from a resource to another (`step a -> b`), or is a processing within one (`step a \"…\"`)",
        "une étape nomme un lien (`step F-042`, le lien écrit `-> db as F-042`), va d'une ressource à une autre (`step a -> b`), ou est un traitement dans l'une d'elles (`step a \"…\"`)",
    ),
    ("{} is computed: it is not required", "{1} est calculée : elle n'est pas obligatoire"),
    (
        "{} is computed: a computed key is computed from written keys",
        "{1} est calculée : une clé calculée l'est à partir de clés écrites",
    ),
    ("{} is computed: {}", "{1} est calculée : {2}"),
    (
        "{}: {} is a {}, not a number nor a list of values",
        "{1} : {2} est de type {3}, ni un nombre ni une liste de valeurs",
    ),
    ("{}: {} and {} have different types ({}, {})", "{1} : {2} et {3} sont de types différents ({4}, {5})"),
    ("a key of the links is written, not computed", "une clé des liens s'écrit, elle n'est pas calculée"),
    (
        "remove `(required)`; make the keys it is computed from required",
        "retirez `(required)` ; rendez obligatoires les clés dont elle est calculée",
    ),
    ("write {} instead", "écrivez plutôt {1}"),
    (
        "a computed key is `max(…)` or `min(…)` of keys of the kind",
        "une clé calculée est `max(…)` ou `min(…)` de clés du type",
    ),
    (
        "a computed key takes numbers, or values of a list ordered as written: `low | medium | high`",
        "une clé calculée prend des nombres, ou les valeurs d'une liste ordonnée comme elle est écrite : `low | medium | high`",
    ),
    (
        "the keys of a computed key are all numbers, or all of the same list of values",
        "les clés d'une clé calculée sont toutes des nombres, ou toutes de la même liste de valeurs",
    ),
    (
        "computed keys are declared on kinds: `kind app { security: max(availability, integrity) }`",
        "les clés calculées se déclarent sur les types : `kind app { security: max(availability, integrity) }`",
    ),
    ("unknown relation: {}", "relation inconnue : {1}"),
    ("unknown edge label: {}", "étiquette d'arête inconnue : {1}"),
    ("unknown group-by level: {}", "niveau de group-by inconnu : {1}"),
    ("unknown style property: {}", "propriété de style inconnue : {1}"),
    ("unknown zone property: {}", "propriété de zone inconnue : {1}"),
    ("unknown render option: {}", "option de rendu inconnue : {1}"),
    ("unknown view attribute: {}", "attribut de vue inconnu : {1}"),
    ("unknown check attribute: {}", "attribut de vérification inconnu : {1}"),
    ("unknown {}: {}", "{1} inconnu : {2}"),
    (
        "view {}: the where of this edge selector keeps no edge",
        "vue {1} : le where de ce sélecteur d'arêtes ne garde aucune arête",
    ),
    ("view {}: path({}, {}): {}", "vue {1} : path({2}, {3}) : {4}"),
    (
        "view {}: follow({}, from: {}) reaches no link carrying {}",
        "vue {1} : follow({2}, from: {3}) n'atteint aucun lien portant {4}",
    ),
    (
        "view {}: edge {} dropped, {} is of kind {}, which frames the view (group-by)",
        "vue {1} : arête {2} abandonnée, {3} est de genre {4}, qui cadre la vue (group-by)",
    ),
    ("view {}: zone {}: {} is not in the view", "vue {1} : zone {2} : {3} n'est pas dans la vue"),
    (
        "view {}: zone {}: its filter matches no node nor frame",
        "vue {1} : zone {2} : son filtre ne correspond à aucun nœud ni cadre",
    ),
    ("view {}: {} is in the zones {} and {}", "vue {1} : {2} est dans les zones {3} et {4}"),
    (
        "view {}: edge {} dropped, {} is neither selected nor liftable via {}",
        "vue {1} : arête {2} abandonnée, {3} n'est ni sélectionné ni élevable via {4}",
    ),
    ("view {}: {}", "vue {1} : {2}"),
    ("the project has errors", "le projet a des erreurs"),
    // The summary of the command line.
    ("{} file(s), {} resource(s), {} link(s), {} view(s)", "{1} fichier(s), {2} ressource(s), {3} lien(s), {4} vue(s)"),
    ("{} error(s), {} warning(s){}", "{1} erreur(s), {2} avertissement(s){3}"),
    (", {} info(s)", ", {1} info(s)"),
    (
        "{} incomplete element(s) (--incomplete for details)",
        "{1} élément(s) incomplet(s) (--incomplete pour le détail)",
    ),
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn codes_texts_and_plurals() {
        assert_eq!(Language::parse("fr-FR"), Some(Language::Fr));
        assert_eq!(Language::parse("EN"), Some(Language::En));
        assert_eq!(Language::parse("de"), None);
        assert_eq!(Language::Fr.text("Views"), "Vues");
        assert_eq!(Language::Fr.text("not in the catalogue"), "not in the catalogue");
        assert_eq!(Language::En.plural("check", 2), "checks");
        assert_eq!(Language::Fr.plural("check", 2), "vérifications");
        assert_eq!(Language::Fr.plural("check", 1), "vérification");
        assert_eq!(Language::Fr.plural("resource", 3), "ressources");
    }

    #[test]
    fn diagnostics_are_translated_by_templates() {
        let fr = Language::Fr;
        assert_eq!(fr.message("unknown attribute: verison"), "attribut inconnu : verison");
        assert_eq!(fr.message("did you mean `version`?"), "vouliez-vous dire `version` ?");
        // A summary inside a message: translated in turn, the names left alone.
        assert_eq!(
            fr.message("check owners failed: 2 nodes selected, none expected: shop.front, shop.back"),
            "vérification owners en échec : 2 nœuds sélectionné(s), aucun attendu : shop.front, shop.back"
        );
        assert_eq!(
            fr.message("check x failed: no edge selected, at least one expected"),
            "vérification x en échec : aucune arête sélectionné(s), au moins un attendu"
        );
        assert_eq!(
            fr.message("view flows: zone dmz: web01 is not in the view"),
            "vue flows : zone dmz : web01 n'est pas dans la vue"
        );
        // Not in the catalogue: as it is. English: as it is.
        assert_eq!(fr.message("something else entirely"), "something else entirely");
        assert_eq!(Language::En.message("unknown attribute: x"), "unknown attribute: x");
        // Every template is a valid regex, and its French numbers its parts.
        for (en, fr_text) in FR_MESSAGES {
            let parts = en.matches("{}").count();
            for i in 1..=parts {
                assert!(fr_text.contains(&format!("{{{i}}}")), "{en}: part {i} missing in {fr_text}");
            }
        }
    }

    #[test]
    fn every_french_text_keeps_the_placeholders_of_its_english() {
        for (en, fr) in FR {
            for placeholder in
                ["{n}", "{kind}", "{name}", "{where}", "{frame}", "{version}", "{example}", "{source}", "{target}"]
            {
                assert_eq!(en.contains(placeholder), fr.contains(placeholder), "{en}");
            }
        }
    }
}
