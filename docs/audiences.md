# Audiences: a site per kind of reader

A registry describes everything: the applications and their data, and also the servers, the subnets, the virtual IPs, the firewalls a flow goes through. Not everyone who needs the map of the applications should read the rest. This document says how to publish a project for several **audiences**, each reading what it is meant to, and how to put the right readers in front of each.

It is for those who publish a project: the authors of its `cadastre.toml` and whoever runs the web server. A reader of a site finds what that site holds on its page **Audience**; a script or an agent, in `api/audience.json` ([the JSON model](api.md), [the guide for agents](api-agents.md)).

## 1. The idea

The site of a project is static files: pages, and the same facts as JSON under `api/`. No server answers its readers, so nothing can decide, request by request, what one of them may see. Hiding in the page what the reader should not read protects nothing: the JSON beside it says it all.

So the line is drawn when the files are written: **one site per audience**, each holding what that audience reads and nothing else. Who may open which is left to what already does that well: the web server and the identity provider in front of it.

```
cadastre site  →  public/
                    index.html         the audiences, a card each
                    audiences.json     the same list, for a client
                    applications/      a whole site, and its api/: applications and data
                    everything/        a whole site, and its api/: the whole project
```

Each folder is a site like any other, with its pages, its search and its API. The web server gives each folder to those with the role for it.

## 2. Declaring the audiences

In `cadastre.toml`, a table per audience, in the order they are listed to the readers:

```toml
[audiences.applications]
title = "Applications and data"
description = "The applications, their flows and the data they carry"
kinds = ["system", "app", "job", "database", "saas", "data", "team", "process"]
hide = ["ip", "host", "url"]

[audiences.everything]
title = "The whole map"
```

| Key | |
|---|---|
| the name (`applications`) | the folder of its site, and its name in the API: lowercase letters, digits, `-` and `_` |
| `title`, `description` | what its readers are shown: on the page listing the audiences, and on the page **Audience** of its site |
| `kinds` | the kinds it publishes. Without it, the audience reads every kind |
| `hide` | the keys it does not publish, on any resource or link: `["ip", "url"]`. Without it, every key of what is published |
| `playground` | whether the playground is beside its site: `true` by default for an audience reading the whole project, and refused with `kinds` or `hide` (the playground publishes the sources of the project) |

`kinds` is a list of what is published, not of what is hidden: a kind added to the project later is published to the audiences that list it, and to no other. A name is a kind or a group of kinds (`flow_endpoint`), and stands, as in a `select`, for the kinds of the project that are like it too. An unknown kind is an error: nothing is written.

`hide` is the other way round, a list of what is left out: the keys of a published kind are its own, and most are meant to be read. List the ones that say where a thing is and how to reach it (`ip`, `host`, `url`, `console`, `cidr`). A key is hidden wherever it is written, on the resources and on the links; a key no resource nor link has is reported when the site is built, as a typo would be. `hide` goes with `kinds` or without: `hide = ["ip", "cidr"]` alone publishes every resource, without its addresses.

A project without `[audiences]` is published as before: one site, of the whole project, in the folder given.

## 3. What an audience reads

The project is compiled whole: the checks, the views and what the compiler deduces (the site of an application, the way of a flow, what a failure takes down) are those of the whole registry. Then each site is cut down to what its audience reads.

**Published:**

- the resources of the kinds listed, with their keys as written;
- the links between two of them, with their port, their layers, their data;
- the views drawing nothing else, and the checks about nothing else.

**Left out:**

| | |
|---|---|
| The resources of the other kinds | no page, no record, no entry in the search, no count |
| What is within one of them | a resource of a published kind written inside a resource that is not published (an application in a server): its qualified name holds the name of what contains it |
| What names one of them | a key of a resource or of a link designating one (`on`, `through`, `rack`, `subnet`) is left out, as written and as resolved. What the compiler deduces through them is cut the same way: the site of an application running on a server, the devices on the way of a flow, the hosts, the members, `failures`, `takes_down` and `failure_pairs`, each list keeping what is published |
| The links with an end among them | a flow from a published application to a server is not a link of this site |
| The views drawing one of them | **a view is published whole or not at all**: as a node, as a frame (`group-by site`), as the end of an edge it is lifted from, in its failure scenario, on its network path. A drawing with holes would be read as the truth |
| The views and checks written with the name of one of them | `select app where failures has fw01` draws applications only, and says of each that it is behind `fw01`. The strings and comments of a view are not read for this, nor its own name and the names of its zones: its title and description are the words of its authors, and `zone hq "Headquarters" [shop]` names a frame, not the site `hq`. The reason the command gives is the name as the compiler resolved it (`it is written with the name of pool serveurs-magasins`) |
| The checks about them | a check selecting a kind that is not published, or whose result names a resource that is not; a check on edges without a `select` is kept when some of the edges it is about are between published resources |
| The keys of `hide` | on every resource and link: in their records, on their pages, in the labels and the tooltips of the diagrams. A view showing one in a column or a label (`columns`, `node_labels`, `edge_labels`) is published without it: `columns: [label, url, description]` becomes `[label, description]`; a table whose columns are all hidden keys is left out, being another table. Its page says which keys it was published without, as its record does (`without_keys` in `api/views/<name>.json`). A view or a check written with one elsewhere, in a filter, a grouping or a pivot (`group`, `count`, `rows`), is left out: `select app where exists(url)` says which applications have one |
| The diagnostics of the compiler | all of them: a message names what it is about. A project with errors says it has some, and publishes neither a view nor a check |
| The playground | it holds the sources of the project and the compiler: the composer of views and the network path between two resources with it |
| The files of the project | `project.json` lists the files something published is declared in, and the names of the modules |

What stays of an application whose server is not published: its description and its keys, its owner, its flows to the other applications with their ports and their data, what it depends on among them. Nothing says where it runs, nor that anything is missing: the site says once, for all of it, that it is a part of the project.

**What is not cut**, and is yours to mind:

- **The texts.** A description, a label, a note, the title of a view, the message of a check are published as written. `description: "Runs on web01 behind the DMZ firewall"` is read by everyone who reads the application.
- **The names you chose.** A view named `fw01-impact` is published under that name if it draws and names nothing else.
- **The keys of a published kind**, unless `hide` lists them: an `ip`, a `host`, a `url` written on an application is published with it. A key is hidden for every kind at once, not for one.
- **What the compiler deduced from a hidden key.** `hide` takes a key out of the records and the drawings. Hiding a key that places things (`on`, `rack`) does not take out what was computed with it: what a failure takes down still counts the server an application runs on. To keep where things run from an audience, do not publish the kinds they run on.
- **The schema.** `api/schema.json` is that of the project for every audience: that a kind `server` exists is no secret. A kind the audience does not read is marked `"published": false`.

## 4. Building

```bash
cadastre site src --out public                           # every audience, each in its folder, and the page listing them
cadastre site src --out public --audience applications   # that one alone, in the folder given, without the page
cadastre serve src --audience applications               # what it reads, as you write: a preview, without the playground
```

The command says, for each audience, what its site holds and what it leaves out, and why:

```
applications: 15 of 38 resources, 5 of 5 links, 10 of 20 views, 2 of 8 checks
  without the keys: host, ip, url
  view eai-flows is published without the keys: url
  view network is not published: it draws server aws-paris.prod.dmz.web01
  view fw01-failure is not published: it is written with the name of firewall paris-dc1.fw01
  check supported-os is not published: it selects the kind server
everything: the whole project
```

This is for the author, in the terminal or the log of the build: none of it is written in a site. Read it when a view you expected is missing; the usual fix is a view of its own for the audience (`select app, database` rather than `select app group-by site`).

**Files of an earlier build.** A page written yesterday for a resource that is no longer published today must not stay on the server. `cadastre site` lists what it writes in each folder (`.cadastre-site`) and, at the next build, removes what it no longer writes: the page of a resource that is gone, the site of an audience that is no longer declared. It removes nothing it did not list: in a folder that holds other files, it warns and leaves them. Deploy the folder as a whole (a sync that deletes, not a copy over).

`cadastre serve` without `--audience` serves the whole project, with the playground: it is the tool of the authors.

## 5. Serving: a folder, a role

The folders are static. In front of them, three things, whatever the tools:

1. **every request is authenticated**, the page listing the audiences included;
2. **each folder asks for a role**, and a reader without it is refused there;
3. **what is not listed is refused**: a folder written tomorrow for a new audience is closed until someone opens it.

### An example: nginx, oauth2-proxy, Microsoft Entra ID

A sketch to adapt and to test, not a configuration this project maintains: the options of oauth2-proxy change from one version to the next.

**In Entra ID**, register an application for the site and give it **app roles**, one per audience (`map.applications`, `map.everything`); assign them to groups or users. A role assigned comes in the `roles` claim of the token. Prefer app roles to groups: the token of a user in many groups no longer lists them.

**oauth2-proxy** signs the readers in and answers nginx on who they are. The settings that matter here: the Entra ID (or OIDC) provider with the tenant, the client and its secret; the `roles` claim read as the groups of the session (`oidc_groups_claim = "roles"`); and, for scripts (below), bearer tokens accepted.

**nginx** serves the folders and asks oauth2-proxy before each request (`auth_request`), with the role the folder needs (`allowed_groups`):

```nginx
server {
  listen 443 ssl;
  server_name map.example.com;
  root /var/www/map;                      # the folder cadastre site wrote

  # oauth2-proxy: signing in, and its callback.
  location /oauth2/ {
    proxy_pass http://127.0.0.1:4180;
    proxy_set_header Host $host;
    proxy_set_header X-Auth-Request-Redirect $request_uri;
  }

  # Who is asking: signed in at all, or holding the role of a folder.
  location = /auth/any {
    internal;
    proxy_pass http://127.0.0.1:4180/oauth2/auth;
    proxy_pass_request_body off;
    proxy_set_header Content-Length "";
    proxy_set_header Host $host;
  }
  location = /auth/applications {
    internal;
    proxy_pass http://127.0.0.1:4180/oauth2/auth?allowed_groups=map.applications,map.everything;
    proxy_pass_request_body off;
    proxy_set_header Content-Length "";
    proxy_set_header Host $host;
  }
  location = /auth/everything {
    internal;
    proxy_pass http://127.0.0.1:4180/oauth2/auth?allowed_groups=map.everything;
    proxy_pass_request_body off;
    proxy_set_header Content-Length "";
    proxy_set_header Host $host;
  }

  # Not signed in: to the sign-in. Signed in without the role: 403.
  error_page 401 = @sign_in;
  location @sign_in { return 302 /oauth2/start?rd=$scheme://$host$request_uri; }

  # Closed by default: what no location below names.
  location / { return 404; }

  # The page listing the audiences: any reader signed in.
  location = /               { auth_request /auth/any; try_files /index.html =404; }
  location = /index.html     { auth_request /auth/any; }
  location = /audiences.json { auth_request /auth/any; }
  location = /site.css       { auth_request /auth/any; }

  # A folder per audience, a role per folder.
  location /applications/ { auth_request /auth/applications; }
  location /everything/   { auth_request /auth/everything; }
}
```

Here the readers of everything read the applications too (`map.applications,map.everything`): say it per folder, the sites do not include one another.

Check it as a reader of each role would, and as someone with none: the address of a page of `everything/` pasted by a reader of `applications/` must answer 403, and so must its JSON (`/everything/api/resources.json`).

Other servers do the same with other words: an application gateway or a static hosting with roles per route, a reverse proxy with an OIDC module. The three rules above are what to look for.

### The page listing the audiences

`index.html`, at the root, shows a card per audience, to every reader signed in: the title and the description you wrote, and the kinds it publishes. It says nothing of the registry. A reader opening an audience they have no role for is refused by the server; the page grays that card beforehand when the site does not answer them (it asks for `<audience>/api/audience.json`). That is a convenience: the protection is the server's.

### Scripts and agents

The API is behind the same door. A script no longer reads it with a bare `curl`: it presents a token, of a service principal holding the role of the audience it reads, and the proxy must accept bearer tokens (oauth2-proxy: `skip_jwt_bearer_tokens`, with the issuer and the audience of the tokens). Give a script the narrowest audience that answers its questions: an agent reading `applications/` cannot repeat what it was never served.

A client knows what it is reading from the API itself:

```json
// api/index.json, api/project.json (audience), api/audience.json
{ "name": "applications", "title": "Applications and data", "partial": true, "kinds": ["app", "data", "database", "…"], "hide": ["host", "ip", "url"] }
```

`"partial": true` means: **what is absent here is not published, it may well exist.** An application without a server in this site is not an application without a server, nor one without a `url` an application that has none. `audiences.json`, at the root, lists the audiences with the address of the site and of the API of each.

## 6. What this does not do

- **It is not access control.** `cadastre site` writes folders; a server that gives every folder to everyone publishes everything.
- **The sources stay whole.** Whoever reads the repository reads the registry, and so do `cadastre export`, `cadastre mcp` and `cadastre serve`, which work from the sources. An audience is a way to publish, not a way to share the files: for that, see `cadastre anonymize`.
- **It does not read your texts.** See § 3: descriptions, labels and titles are published as written.
- **A project with errors publishes little.** While the registry has errors its views are not drawn, for an audience as for the whole site, and the site of an audience says only that the project has errors: fix them before publishing. A failing check is not an error of the registry: the views are drawn, and the check is shown as failed to the audiences that read it.
