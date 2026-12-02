# Cadastre in the browser

The compiler core built as WebAssembly, its JavaScript wrapper, and a playground.

## Building the module

The parser is C code, so building for `wasm32-unknown-unknown` needs a C compiler able to target WebAssembly, such as clang or `zig cc`, given through `CC_wasm32_unknown_unknown` and `AR_wasm32_unknown_unknown`.

```bash
cd compiler
cargo build -p cadastre-wasm --target wasm32-unknown-unknown --profile wasm
cp target/wasm32-unknown-unknown/wasm/cadastre_wasm.wasm ../web/
```

**With zig** (Windows especially, where clang is rarely installed): zig names the target `wasm32-freestanding` and refuses the `--target=wasm32-unknown-unknown` that cargo passes; the scripts of [`zig/`](zig) translate it.

```bash
# Windows (Git Bash): the .cmd scripts, by their Windows path
CC_wasm32_unknown_unknown="$(cygpath -w ../web/zig/cc.cmd)" AR_wasm32_unknown_unknown="$(cygpath -w ../web/zig/ar.cmd)" \
  cargo build -p cadastre-wasm --target wasm32-unknown-unknown --profile wasm
# Linux, macOS
CC_wasm32_unknown_unknown=../web/zig/cc.sh AR_wasm32_unknown_unknown=../web/zig/ar.sh \
  cargo build -p cadastre-wasm --target wasm32-unknown-unknown --profile wasm
```

The module carries the version and the commit it is built from (`version`, `0.1.0 (a1b2c3d)`), as the compiler does.

The `wasm` profile optimizes for size (`opt-level = "z"`), and Tree-sitter is built without `std`, so without the regular expressions of query predicates, which our queries do not use: about 1.4 MB, 465 KB compressed. `wasm-opt -Oz` would save 13 % more uncompressed, but the compressed module would grow slightly.

## Interface

The module has no imports and a JSON-in, JSON-out interface, wrapped by [`cadastre.js`](cadastre.js):

```js
import { load } from "./cadastre.js";
const cadastre = await load("./cadastre_wasm.wasm");
const { diagnostics, outputs } = cadastre.build({ files: [{ path: "infra.ca", text: "…" }], view: "network" });
const ranges = cadastre.highlight("server web01"); // [[0, 6, "type"], [7, 12, "variable"]]
const views = cadastre.parts("view flows { select app }"); // [{ name, select: { kinds: ["app"], range… }, … }]
const way = cadastre.path(project, "web01", "erp01"); // { found, steps: [["sw-01", "sw-02"], ["fw01"]], resources… }
const impact = cadastre.impact(project, ["web01", "web02"]); // { down, teams: [{ id, owns, operates }], systems, unowned… }
```

`path(project, from, to)` is the network path between two resources (the `project` as `project.json` gives it: `{ files, modules }`): what `render traversal` draws for `edges path(from, to)`, as data; `build` answers it too, with `"path": { "from": …, "to": … }`. Its record is described in [docs/api-agents.md](../docs/api-agents.md), § 5.

For the composer of views, `build` also answers `facts` (with `"facts": true`: the kinds, layers, keys and their values, resources and recipes of the project), `insight` (with `"insight": true` and a `view`: its counts, what each node of its DOT stands for, the layers of each edge, the links it loses, the drawings of their own it has something for, `racks`, `traversal`, `sequence`) and `variants` (with `"variants": "<view>"`: what each view written after that one in its file would draw against it, the nodes and edges it adds and removes, `ok: false` for one with an error; the proposals of the composer are evaluated so, in one build); `parts` gives the views of a `.cav` text clause by clause, each with its range in string indices, to rewrite one clause and leave the rest of the text as it is (`cadastre_core::compose`).

## Publishing a project

The compiler shows a project in the playground, without the examples: its views and its files, edited in the page to try something (nothing is saved: the page says so, and gives the files back as published).

```bash
cadastre serve src                        # http://127.0.0.1:8080/: the site of the project, with the playground under /playground/
cadastre serve src --host 0.0.0.0 --port 8080 --title "Our IS"
cadastre site src --out public            # the same site, as a folder for a static web server
```

- `cadastre serve` serves the site of the project (see the guide, § The site) and, under `playground/`, this page with `project.json`, the files of the project read again as they change: always up to date, nothing to rebuild. It listens on `127.0.0.1` unless given `--host`; `--port 0` takes any free port, said on the first line of its output. The pages of the playground and `project.json` are served without waiting for the site to be generated.
- `cadastre site` writes the site of the project and, under `playground/`, this page, the module, Graphviz for the browser and `project.json`, to publish from the continuous integration:

  ```yaml
  pages:
    script:
      - cadastre site src --out public --title "Our IS"
    artifacts:
      paths: [public]
  ```

- The page comes with the executable of the releases (`playground/` beside it), otherwise from `--playground <folder>` or the `CADASTRE_PLAYGROUND` variable: a folder built by `build-playground.py --no-examples`, or the `cadastre-playground` archive unzipped.
- The name shown is `--title`, otherwise the name of the directory (of its parent for `src`).

## Links

The address of the page names what it shows, in its hash (never sent to the server): `#view=flux-pricing&format=svg`, `#example=retail&view=landscape` in the demo. **Copy link** copies it; opening the link shows the same view, the same format. A link to an ad-hoc view of the playground before the composer (`#q=K07NSU0u…`) opens the composer on that view.

## The home page

`demo.html` is the home page of [cadastre-lang.org](https://cadastre-lang.org/), built by [`build-demo.mjs`](build-demo.mjs) with the module above:

```bash
node web/build-demo.mjs --wasm web/cadastre_wasm.wasm --examples examples --out site/index.html
```

Its code is colored at build time by the grammar of the language, as in the playground and the editors (`highlight`). Its examples are taken from `examples/`: `<pre class="code" data-file="tutorial/registry.ca">` gets a file, `<pre class="code" data-view="retail/landscape">` the block of a view with the comment above it, `<pre class="mermaid" data-sequence="reference/invoicing-process">` the sequence diagram of a view, drawn by the page with Mermaid. `<div class="composer" data-composer="reference">` gets the composer of views in small: the apps of that example and three words to take or leave, each of the eight views they make drawn at build time by Graphviz (`dot` on the `PATH`), so that the page shows what a word changes without loading the compiler. A view or a file that is not found fails the build. The pictures of the gallery are the diagrams of the sites of the examples, published beside it (`retail/views/landscape.svg`), as the Pages workflow does.

## The network path

[`path.html`](path.html) draws the network path between two resources and lists the devices on it, the firewalls marked: `path.html#from=web01&to=erp01`, with a form to change its ends; `&embed` leaves the drawing and the devices alone, for an `<iframe>` in another page (*Embed…* gives its code). It reads the project from `project.json` beside it (`cadastre site`, `cadastre serve`), otherwise an example (`#example=reference`), and computes the path in the page.

## A scenario of failures

[`impact.html`](impact.html) simulates resources failing together and says which teams it concerns: `impact.html#failing=web01,web02`, the resources chosen in a form (a server, a site, a system failing as what it contains), each removed by its ×. It lists the teams owning or operating what is unavailable then, the team with the most first, with those failing marked apart, the systems concerned, what is down without a team, and draws what is unavailable (its view opens in the composer). `&embed` leaves the teams and the drawing alone, for an `<iframe>`. It reads the project as `path.html` does, and computes the scenario in the page (`cadastre.impact`, `cadastre_core::api::impact`).

## The composer of views

[`compose.html`](compose.html) writes a view by taking words among those it proposes, each showing what it changes in the diagram before it is taken; the code of the view is rewritten clause by clause (see the guide, § The composer of views). It loads a project as the playground does: `project.json` beside it (published by `cadastre site` or `cadastre serve`), an example (`compose.html#example=retail`), or the files of the playground of the same tab (`#local`, a folder opened in it). Its address says what it opens: `#view=flows` a view of the project to change, `#around=billing` a view around a resource, `#new` the recipes, `#q=…` a view shared by its link. Under `cadastre serve --edit`, *Save* posts the view to `/__edit`, which writes it into its file.

## Self-hosting the playground

The releases hold `cadastre-playground-<version>.zip`: unzip it on any static web server (IIS, nginx, Apache…) and open `index.html`. It holds the page, the WebAssembly module, Graphviz for the browser and the examples, and loads nothing from the internet; the files of a project opened in it are read by the browser and sent nowhere.

To build it from the repository, the module first (see above), then:

```bash
python web/build-playground.py --wasm compiler/target/wasm32-unknown-unknown/wasm/cadastre_wasm.wasm --out playground
```

The script downloads Graphviz for the browser once, from the CDN the page uses (`--viz viz-standalone.js` to give a copy instead). Served from the repository, the page loads Graphviz from that CDN and the examples from `../examples/`.

**After a `cargo install`**, rebuild the playground too: `cargo install` replaces the executable, not the `playground/` folder beside it, and a playground of another build may report other diagnostics than `cadastre check`. `cadastre site` and `cadastre serve` warn when the module of the playground is not of the build of the compiler, and the published page shows *Another version than the compiler*, with both versions in its tooltip.

## Playground

[`index.html`](index.html) is a playground:

- edit the files of an example project, or open a folder of your own: its `.ca`, `.cav` and `.cac` files are read by the page and stay in your browser;
- browse the files in a tree, folders folding;
- show a view with the play icon in the margin before it, or with `Ctrl+Enter` in it; the name of the view shown, beside the formats, leads to its definition; to try a view, edit one in its file, or compose it (*Compose a view*, § The composer of views);
- see the diagram, the table, ASCII art, text, Mermaid or DOT output as you type, and download a view as a draw.io file, laid out like the diagram, or its table as an Excel workbook or a CSV file, generated in the page;
- the problems of the project (errors, warnings, what is incomplete) are on a page of their own, the tab *Problems* with their count, each leading to where it is written; nothing of them under a drawing, except the errors that keep a view from being drawn, shown in its place;
- *Import, export…* holds what is not for every day: importing a Terraform state or an inventory in CSV, exporting the whole registry (ArchiMate, GraphML, JSON), and `strict`;
- zoom around the cursor with the wheel and move a diagram by dragging (or with the buttons of its corner: zoom in, out, fit, 1:1), the zoom of each view kept while it is drawn again;
- move a view by hand (*Movable*): the diagram laid out by Graphviz like the SVG, drawn by Cytoscape.js loaded from a CDN, its nodes and frames dragged (a frame with its content), its edges bent (drag an edge, a straight one by its middle, or right click to add or remove a bend), and saved as a PNG; nothing goes back to the files, the positions live in the page;
- share a view by its link (see Links).

With `project.json` beside it (`cadastre serve`, `cadastre site`), the page shows that project only; its `compiler` field is the build of the compiler that published it, compared with the module's; its `site` field (`../`) is where the site of the project starts, and the header links back to it: to the page of the view shown, or to the home. Its `language` field (`en`, `fr`) is the language of the page and of the words of the diagrams; without it, the page follows the language of the browser.

The editor is highlighted by the module itself, from the grammar's [`highlights.scm`](../grammar/queries/highlights.scm), like the language server. SVG is rendered in the page by a WebAssembly build of Graphviz ([`@viz-js/viz`](https://github.com/mdaines/viz-js)). Serve the repository root and open `/web/`:

```bash
python -m http.server 8000
```
