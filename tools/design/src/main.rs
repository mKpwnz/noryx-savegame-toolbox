use serde_json::{Value, json};
use std::{error::Error, fs, path::PathBuf};

fn reference(name: &str) -> Value {
    json!({"$ref":name})
}
fn field(name: &str, path: &str) -> Value {
    json!({"$ref":name,"field":path})
}
fn color(name: &str) -> Value {
    json!({"$var":name})
}
fn label(name: &str, text: &str, bounds: [f64; 4], size: f64, tone: &str) -> Value {
    json!({"type":"text","name":name,"text":text,"x":bounds[0],"y":bounds[1],
        "width":bounds[2],"height":bounds[3],"props":{"fontFamily":"Inter",
        "fontSize":size,"fontWeight":400,"fill":color(tone),"textAutoResize":"height"}})
}

struct Blueprint {
    steps: Vec<Value>,
}
impl Blueprint {
    fn step(&mut self, command: &str, alias: &str, params: Value) {
        assert!(self.steps.len() < 1500, "Design step limit exceeded");
        assert!(!command.is_empty());
        self.steps
            .push(json!({"command":command,"as":alias,"params":params}));
    }
    fn surface(
        &mut self,
        alias: &str,
        parent: Option<&str>,
        bounds: [f64; 4],
        tone: &str,
        children: Vec<Value>,
    ) {
        let mut params = json!({"type":"frame","name":alias,"x":bounds[0],"y":bounds[1],
            "width":bounds[2],"height":bounds[3],"props":{"fill":color(tone),"cornerRadius":8},"children":children});
        if let Some(parent) = parent {
            params["parent"] = reference(parent);
        }
        self.step("node.create", alias, params);
        self.text_styles(alias, &children);
    }
    fn component(
        &mut self,
        alias: &str,
        name: &str,
        bounds: [f64; 4],
        tone: &str,
        children: Vec<Value>,
    ) {
        self.step("node.create", alias, json!({"type":"component","name":name,"x":bounds[0],"y":bounds[1],
            "width":bounds[2],"height":bounds[3],"props":{"fill":color(tone),"cornerRadius":4},"children":children}));
        self.text_styles(alias, &children);
    }
    fn text_styles(&mut self, alias: &str, children: &[Value]) {
        for (index, child) in children.iter().enumerate().take(64) {
            if child["type"] != "text" {
                continue;
            }
            let size = child["props"]["fontSize"].as_f64().unwrap_or(14.);
            let style = if size >= 26. {
                "Type/Display"
            } else if size >= 18. {
                "Type/Title"
            } else if size >= 13. {
                "Type/Body"
            } else {
                "Type/Caption"
            };
            self.step(
                "style.apply",
                &format!("{alias}-style-{index}"),
                json!({
                    "ids":[field(alias, &format!("children/{index}/id"))], "style":style
                }),
            );
        }
    }
    fn text_property(&mut self, component: &str, index: usize, name: &str, default: &str) {
        self.step("component.addProperty", &format!("{component}-{name}"), json!({"id":reference(component),
            "name":name,"type":"text","default":default,"layer":field(component,&format!("children/{index}/id"))}));
    }
    fn instance(&mut self, alias: &str, component: &str, parent: &str, xy: [f64; 2], props: Value) {
        self.step("instance.create", alias, json!({"component":reference(component),"parent":reference(parent),"x":xy[0],"y":xy[1]}));
        if props.as_object().is_some_and(|p| !p.is_empty()) {
            self.step(
                "instance.setProperties",
                &format!("{alias}-props"),
                json!({"ids":[reference(alias)],"properties":props}),
            );
        }
    }
    fn foundation(&mut self) {
        self.step(
            "file.rename",
            "document",
            json!({"name":"NORYX Uptime Tools - Design System & Tool Hub"}),
        );
        self.step(
            "page.rename",
            "foundation-page",
            json!({"name":"01 Foundations"}),
        );
        self.step(
            "variable.createCollection",
            "theme",
            json!({"name":"Theme","modes":["Dark","Light"]}),
        );
        for (name, size) in [
            ("Display", 28.),
            ("Title", 20.),
            ("Body", 14.),
            ("Caption", 12.),
        ] {
            self.step("style.create", &format!("type-{name}"), json!({"type":"text",
                "name":format!("Type/{name}"),"value":{"fontFamily":"Inter","fontSize":size,"fontWeight":400}}));
        }
        let palette = [
            ("OnAccent", "#001323", "#FFFFFF"),
            ("Canvas", "#09090B", "#ECEEF3"),
            ("Island", "#121215", "#FFFFFF"),
            ("Surface", "#1C1C21", "#F2F4F8"),
            ("Text", "#E7E9EF", "#20242C"),
            ("Muted", "#A6ACB9", "#556173"),
            ("Accent", "#0792F1", "#0675C1"),
            ("Selected", "#08283F", "#DEEFFB"),
            ("Border", "#303038", "#D4D9E3"),
            ("Addition", "#0F3021", "#DDF2E5"),
            ("Removal", "#371D24", "#FCE2E7"),
        ];
        for (name, dark, light) in palette {
            self.step(
                "variable.create",
                &format!("var-{name}"),
                json!({"collection":reference("theme"),
                "name":name,"type":"color","values":{"Dark":dark,"Light":light}}),
            );
        }
        self.surface("Foundation board", None, [0.,0.,1440.,900.], "Canvas", vec![
            label("Title","NORYX | Uptime Tools",[32.,32.,900.,40.],28.,"Text"),
            label("Subtitle","Shared foundations / editable tokens / desktop islands",[32.,82.,1000.,24.],14.,"Muted"),
            label("Spacing","8 px canvas, island gap and sidebar inset. 4 px controls. 8 px islands.",[32.,680.,1300.,28.],18.,"Text"),
            label("Controls","36 px buttons and inputs. 1 px input border. 64 px draggable header.",[32.,728.,1300.,28.],18.,"Text"),
            label("Status","Proposal: tool hub and contextual navigation. Existing save protections remain.",[32.,792.,1300.,36.],14.,"Muted"),
        ]);
        for (i, (name, _, _)) in palette.into_iter().skip(1).enumerate() {
            let x = 32. + (i % 5) as f64 * 278.;
            let y = 150. + (i / 5) as f64 * 240.;
            self.surface(
                &format!("Swatch {name}"),
                Some("Foundation board"),
                [x, y, 254., 200.],
                name,
                vec![label(
                    "Token",
                    name,
                    [16., 152., 220., 25.],
                    16.,
                    if name == "Text" { "Canvas" } else { "Text" },
                )],
            );
        }
    }
    fn components(&mut self) {
        self.step(
            "page.add",
            "components-page",
            json!({"name":"02 Components"}),
        );
        for (i, (alias, name, tone)) in [
            ("primary", "Style=Primary, State=Default", "Accent"),
            ("secondary", "Style=Secondary, State=Default", "Surface"),
            ("selected", "Style=Secondary, State=Selected", "Selected"),
        ]
        .into_iter()
        .enumerate()
        {
            self.component(
                alias,
                name,
                [i as f64 * 190., 0., 168., 36.],
                tone,
                vec![label(
                    "Label",
                    "Open tool",
                    [12., 8., 144., 22.],
                    13.,
                    "Text",
                )],
            );
            self.text_property(alias, 0, "Label", "Open tool");
        }
        self.step(
            "component.combineVariants",
            "button-set",
            json!({"ids":[reference("primary"),reference("secondary"),reference("selected")]}),
        );
        for (i, (alias, state)) in [("input-default", "Default"), ("input-focus", "Focused")]
            .into_iter()
            .enumerate()
        {
            self.component(
                alias,
                &format!("State={state}"),
                [i as f64 * 380., 140., 344., 36.],
                "Surface",
                vec![label(
                    "Value",
                    "My Sandbox",
                    [12., 8., 320., 22.],
                    13.,
                    "Text",
                )],
            );
            self.step("node.set",&format!("{alias}-border"),json!({"ids":[reference(alias)],"stroke":color(if i==0{"Border"}else{"Accent"}),"strokeWeight":1}));
            self.text_property(alias, 0, "Value", "My Sandbox");
        }
        self.step(
            "component.combineVariants",
            "input-set",
            json!({"ids":[reference("input-default"),reference("input-focus")]}),
        );
        for (i, (alias, state, tone)) in [
            ("nav-default", "Default", "Surface"),
            ("nav-selected", "Selected", "Selected"),
        ]
        .into_iter()
        .enumerate()
        {
            self.component(
                alias,
                &format!("State={state}"),
                [i as f64 * 310., 280., 268., 64.],
                tone,
                vec![
                    label("Icon", "▦", [12., 20., 20., 24.], 18., "Muted"),
                    label("Title", "General", [44., 11., 210., 22.], 13., "Text"),
                    label(
                        "Description",
                        "Theme and previews",
                        [44., 36., 210., 18.],
                        11.,
                        "Muted",
                    ),
                ],
            );
            self.text_property(alias, 1, "Title", "General");
            self.text_property(alias, 2, "Description", "Theme and previews");
        }
        self.step(
            "component.combineVariants",
            "nav-set",
            json!({"ids":[reference("nav-default"),reference("nav-selected")]}),
        );
        for (i, (alias, name, tone, status)) in [
            ("mod-default", "Available", "Surface", "Ready to add"),
            ("mod-added", "Added", "Addition", "Pending addition"),
            ("mod-removed", "Removed", "Removal", "Pending removal"),
        ]
        .into_iter()
        .enumerate()
        {
            self.component(
                alias,
                &format!("State={name}"),
                [i as f64 * 400., 430., 376., 108.],
                tone,
                vec![
                    label(
                        "Title",
                        "NORYX Networking",
                        [16., 16., 340., 24.],
                        14.,
                        "Text",
                    ),
                    label(
                        "Version",
                        "Version 0.1.8",
                        [16., 46., 340., 20.],
                        12.,
                        "Muted",
                    ),
                    label("Status", status, [16., 78., 340., 20.], 12., "Text"),
                ],
            );
            self.text_property(alias, 0, "Title", "NORYX Networking");
            self.text_property(alias, 1, "Version", "Version 0.1.8");
            self.text_property(alias, 2, "Status", status);
        }
        self.step("component.combineVariants","mod-set",json!({"ids":[reference("mod-default"),reference("mod-added"),reference("mod-removed")]}));
        self.component(
            "tool-tile",
            "Tool card",
            [0., 640., 432., 180.],
            "Surface",
            vec![
                label("Title", "Mod manager", [24., 28., 352., 32.], 22., "Text"),
                label(
                    "Description",
                    "Manage hardware in existing save variants.",
                    [24., 78., 352., 44.],
                    14.,
                    "Muted",
                ),
                label("Action", "Open tool →", [24., 138., 352., 24.], 13., "Text"),
            ],
        );
        self.text_property("tool-tile", 0, "Title", "Mod manager");
        self.text_property(
            "tool-tile",
            1,
            "Description",
            "Manage hardware in existing save variants.",
        );
        for (alias, name) in [
            ("button-set", "Button"),
            ("input-set", "Input"),
            ("nav-set", "Sidebar item"),
            ("mod-set", "Mod card"),
        ] {
            self.step(
                "node.set",
                &format!("{alias}-name"),
                json!({"ids":[reference(alias)],"name":name}),
            );
        }
    }
    fn vector_icons(&mut self) {
        let icons = [
            ("generic", "mods.svg"),
            ("garage", "map-garage.svg"),
            ("basement", "map-basement.svg"),
            ("colocation", "map-colocation.svg"),
            ("campus", "map-campus.svg"),
        ];
        for (index, (name, file)) in icons.into_iter().enumerate() {
            let alias = format!("icon-{name}");
            self.step(
                "file.import",
                &format!("{alias}-svg"),
                json!({"path":format!("assets/{file}")}),
            );
            self.step("component.create", &alias, json!({}));
            self.step("node.set",&format!("{alias}-name"),json!({"ids":[reference(&alias)],"name":format!("Icons/{name}"),"x":index as f64*100.,"y":1960.}));
            self.step(
                "node.find",
                &format!("{alias}-vectors"),
                json!({"root":reference(&alias),"type":"vector","limit":32}),
            );
            self.step(
                "node.set",
                &format!("{alias}-color"),
                json!({"ids":field(&format!("{alias}-vectors"),"ids"),"stroke":color("Muted")}),
            );
        }
        for alias in ["nav-default", "nav-selected"] {
            self.step(
                "node.set",
                &format!("{alias}-hide-placeholder"),
                json!({"ids":[field(alias,"children/0/id")],"visible":false}),
            );
            self.instance(
                &format!("{alias}-icon"),
                "icon-generic",
                alias,
                [12., 20.],
                json!({}),
            );
            if alias == "nav-default" {
                self.step("component.addProperty",&format!("{alias}-icon-slot"),json!({"id":reference(alias),"name":"Icon","type":"instanceSwap",
                "layer":reference(&format!("{alias}-icon")),"preferred":[reference("icon-generic"),reference("icon-garage"),reference("icon-basement"),reference("icon-colocation"),reference("icon-campus")]}));
            } else {
                self.step("component.bindProperty", "selected-icon-binding", json!({"layer":reference(&format!("{alias}-icon")),"property":"Icon","field":"mainComponent"}));
            }
        }
    }
    fn extra_components(&mut self) {
        for (i, (alias, state)) in [("select-closed", "Closed"), ("select-open", "Open")]
            .into_iter()
            .enumerate()
        {
            let mut children = vec![label(
                "Label",
                "System  ⌄",
                [12., 8., 144., 22.],
                13.,
                "Text",
            )];
            if i == 1 {
                children.push(label(
                    "Options",
                    "System\nLight\nDark",
                    [12., 52., 144., 90.],
                    14.,
                    "Text",
                ));
            }
            self.component(
                alias,
                &format!("State={state}"),
                [i as f64 * 210., 900., 168., if i == 0 { 36. } else { 150. }],
                "Surface",
                children,
            );
            self.text_property(alias, 0, "Label", "System  ⌄");
        }
        self.step(
            "component.combineVariants",
            "select-set",
            json!({"ids":[reference("select-closed"),reference("select-open")]}),
        );
        self.step(
            "node.set",
            "name-select",
            json!({"ids":[reference("select-set")],"name":"Select"}),
        );
        for (i, (alias, state, tone)) in [
            ("badge-use", "In use", "Surface"),
            ("badge-added", "Pending addition", "Addition"),
            ("badge-removed", "Pending removal", "Removal"),
        ]
        .into_iter()
        .enumerate()
        {
            self.component(
                alias,
                &format!("Status={state}"),
                [480. + i as f64 * 170., 900., 148., 24.],
                tone,
                vec![label("Label", state, [8., 4., 132., 18.], 11., "Text")],
            );
            self.text_property(alias, 0, "Label", state);
        }
        self.step("component.combineVariants","badge-set",json!({"ids":[reference("badge-use"),reference("badge-added"),reference("badge-removed")]}));
        self.step(
            "node.set",
            "name-badge",
            json!({"ids":[reference("badge-set")],"name":"Badge"}),
        );
        for (i, (alias, state, tone)) in [
            ("toggle-on", "On", "Accent"),
            ("toggle-off", "Off", "Border"),
        ]
        .into_iter()
        .enumerate()
        {
            self.component(alias,&format!("State={state}"),[1020.+i as f64*90.,900.,40.,24.],tone,
                vec![json!({"type":"ellipse","name":"Thumb","x":if i==0{20.}else{4.},"y":4.,"width":16.,"height":16.,"props":{"fill":color("Text")}})]);
            self.step(
                "node.set",
                &format!("{alias}-radius"),
                json!({"ids":[reference(alias)],"cornerRadius":12}),
            );
        }
        self.step(
            "component.combineVariants",
            "toggle-set",
            json!({"ids":[reference("toggle-on"),reference("toggle-off")]}),
        );
        self.step(
            "node.set",
            "name-toggle",
            json!({"ids":[reference("toggle-set")],"name":"Toggle"}),
        );
        self.component(
            "island-header",
            "Island / Header",
            [0., 1120., 284., 48.],
            "Island",
            vec![label(
                "Title",
                "Savegames",
                [16., 14., 250., 24.],
                13.,
                "Text",
            )],
        );
        self.text_property("island-header", 0, "Title", "Savegames");
        self.component(
            "island-footer",
            "Island / Footer",
            [340., 1120., 840., 72.],
            "Island",
            vec![label(
                "Summary",
                "1 addition · 1 removal",
                [20., 24., 350., 28.],
                13.,
                "Text",
            )],
        );
        self.text_property("island-footer", 0, "Summary", "1 addition · 1 removal");
        self.instance(
            "footer-secondary",
            "secondary",
            "island-footer",
            [480., 18.],
            json!({"Label":"Review changes"}),
        );
        self.instance(
            "footer-primary",
            "primary",
            "island-footer",
            [656., 18.],
            json!({"Label":"Create variant"}),
        );
        self.component("activity-dialog","Dialog / Activity",[0.,1280.,1120.,600.],"Surface",vec![
            label("Title","Reviewing changes",[20.,20.,1080.,32.],20.,"Text"),
            label("Summary","SUMMARY\n\nCampus Lab\n4 additions · 0 removals\n\n+ NORYX AI\n+ NORYX Game Hosting\n+ NORYX Networking\n+ NORYX Server Collection",[24.,84.,420.,450.],14.,"Text"),
            label("Tasks","TO DO\n\n✓ Read source save and metadata\n✓ Check selected removals\n› Validate package versions and hashes\n○ Check dependencies\n○ Verify preserved save bytes",[480.,84.,616.,300.],14.,"Text"),
            label("Activity","CURRENT ACTIVITY\nValidating selected packages…",[480.,418.,616.,80.],14.,"Muted"),
        ]);
        for alias in ["island-header", "island-footer", "activity-dialog"] {
            self.step(
                "node.set",
                &format!("{alias}-radius"),
                json!({"ids":[reference(alias)],"cornerRadius":8}),
            );
        }
    }
    fn header(&mut self, screen: &str, tool: &str) {
        self.surface(
            &format!("{screen}-header"),
            Some(screen),
            [0., 0., 1440., 64.],
            "Canvas",
            vec![
                label(
                    "Brand",
                    "NORYX | Uptime Tools",
                    [20., 19., 280., 28.],
                    16.,
                    "Text",
                ),
                label("Tool", tool, [498., 22., 400., 24.], 14., "Text"),
                label(
                    "Window controls",
                    "—        □        ×",
                    [1296., 10., 140., 28.],
                    14.,
                    "Muted",
                ),
            ],
        );
        self.instance(
            &format!("{screen}-home"),
            "secondary",
            &format!("{screen}-header"),
            [316., 14.],
            json!({"Label":"← All tools"}),
        );
    }
    fn sidebar(&mut self, screen: &str, title: &str, x: f64, names: &[(&str, &str)]) {
        let header = format!("{screen}-{title}-title");
        self.surface(
            &header,
            Some(screen),
            [x, 72., 284., 48.],
            "Island",
            vec![label("Title", title, [16., 14., 250., 24.], 13., "Text")],
        );
        let body = format!("{screen}-{title}-body");
        self.surface(&body, Some(screen), [x, 128., 284., 764.], "Island", vec![]);
        for (i, (name, description)) in names.iter().enumerate() {
            let mut props = json!({"Title":name,"Description":description});
            if title == "Maps" {
                props["Icon"] = reference(match *name {
                    "Garage" => "icon-garage",
                    "Basement" => "icon-basement",
                    "Data Center" => "icon-colocation",
                    _ => "icon-campus",
                });
            }
            self.instance(
                &format!("{body}-{i}"),
                if i == 0 {
                    "nav-selected"
                } else {
                    "nav-default"
                },
                &body,
                [8., 8. + i as f64 * 72.],
                props,
            );
        }
    }
    fn screens(&mut self, suffix: &str, light: bool) {
        self.step(
            "page.add",
            &format!("screens-{suffix}"),
            json!({"name":if light{"04 Light preview"}else{"03 Tool hub proposal"}}),
        );
        for (i, name) in ["Home", "Mods", "Sandbox", "Settings"]
            .into_iter()
            .enumerate()
        {
            let alias = format!("{name}-{suffix}");
            self.surface(
                &alias,
                None,
                [(i % 2) as f64 * 1544., (i / 2) as f64 * 1004., 1440., 900.],
                "Canvas",
                vec![],
            );
            if light {
                self.step("variable.setMode",&format!("{alias}-mode"),json!({"ids":[reference(&alias)],"collection":reference("theme"),"mode":"Light"}));
            }
            self.header(
                &alias,
                match name {
                    "Home" => "Tools",
                    "Mods" => "Mod manager  /  Library",
                    "Sandbox" => "Sandbox creator  /  New world",
                    _ => "Settings",
                },
            );
        }
        self.home_screen(suffix);
        self.mods_screen(suffix);
        self.sandbox_screen(suffix);
        self.settings_screen(suffix);
        let home = format!("Home-{suffix}");
        for name in ["Home", "Mods", "Sandbox", "Settings"] {
            let alias = format!("{name}-{suffix}");
            self.step(
                "proto.interaction.add",
                &format!("{alias}-home-link"),
                json!({"id":reference(&format!("{alias}-home")),"dest":reference(&home)}),
            );
        }
        self.step(
            "proto.flow.add",
            &format!("flow-{suffix}"),
            json!({"start":reference(&home),"name":format!("Tool hub / {suffix}")}),
        );
    }
    fn home_screen(&mut self, suffix: &str) {
        let home = format!("Home-{suffix}");
        self.surface(
            &format!("{home}-body"),
            Some(&home),
            [8., 72., 1424., 820.],
            "Island",
            vec![
                label(
                    "Heading",
                    "Your Uptime workspace",
                    [32., 32., 1000., 44.],
                    28.,
                    "Text",
                ),
                label(
                    "Intro",
                    "Choose a tool. Each tool has its own focused navigation.",
                    [32., 89., 1100., 28.],
                    16.,
                    "Muted",
                ),
                label(
                    "Future",
                    "More tools can appear here without extending the global menu.",
                    [32., 462., 1200., 32.],
                    16.,
                    "Muted",
                ),
            ],
        );
        for (i, (tool, title, description)) in [
            (
                "Mods",
                "Mod manager",
                "Add compatible hardware or remove unused packs.",
            ),
            (
                "Sandbox",
                "Sandbox creator",
                "Choose a map, money and EDD for a new world.",
            ),
            (
                "Settings",
                "Settings",
                "Appearance, game detection and save protection.",
            ),
        ]
        .into_iter()
        .enumerate()
        {
            let tile = format!("{home}-open-{tool}");
            self.instance(
                &tile,
                "tool-tile",
                &format!("{home}-body"),
                [32. + i as f64 * 464., 176.],
                json!({"Title":title,"Description":description}),
            );
            self.step(
                "proto.interaction.add",
                &format!("{tile}-link"),
                json!({"id":reference(&tile),"dest":reference(&format!("{tool}-{suffix}"))}),
            );
        }
    }

    fn mods_screen(&mut self, suffix: &str) {
        let mods = format!("Mods-{suffix}");
        self.sidebar(
            &mods,
            "Savegames",
            8.,
            &[
                ("Campus Lab", "Sandbox · Campus · $1,000,000"),
                ("Data Center", "Sandbox · Data Center · $500,000"),
                ("Garage Workshop", "Sandbox · Garage · $100,000"),
            ],
        );
        self.sidebar(
            &mods,
            "Snapshots",
            300.,
            &[
                ("Day 12", "Auto · Modded"),
                ("Before expansion", "Manual · Modded"),
            ],
        );
        self.surface(
            &format!("{mods}-title"),
            Some(&mods),
            [592., 72., 840., 96.],
            "Island",
            vec![
                label(
                    "Title",
                    "Day 12 — Campus Lab",
                    [20., 18., 800., 32.],
                    20.,
                    "Text",
                ),
                label(
                    "Meta",
                    "Campus · Day 12 · $1,000,000",
                    [20., 60., 800., 22.],
                    13.,
                    "Muted",
                ),
            ],
        );
        self.surface(
            &format!("{mods}-content"),
            Some(&mods),
            [592., 176., 840., 636.],
            "Island",
            vec![
                label(
                    "Installed",
                    "Installed mods",
                    [16., 18., 390., 28.],
                    14.,
                    "Text",
                ),
                label(
                    "Registered",
                    "In this save",
                    [440., 18., 380., 28.],
                    14.,
                    "Text",
                ),
            ],
        );
        for (i, (name, version)) in [
            ("NORYX Networking", "Version 0.1.8"),
            ("NORYX Server Collection", "Version 0.1.6"),
        ]
        .into_iter()
        .enumerate()
        {
            self.instance(
                &format!("{mods}-installed-{i}"),
                "mod-default",
                &format!("{mods}-content"),
                [16., 64. + i as f64 * 116.],
                json!({"Title":name,"Version":version}),
            );
            self.instance(
                &format!("{mods}-registered-{i}"),
                if i == 0 { "mod-added" } else { "mod-removed" },
                &format!("{mods}-content"),
                [440., 64. + i as f64 * 116.],
                json!({"Title":name,"Version":version}),
            );
        }
        self.surface(
            &format!("{mods}-footer"),
            Some(&mods),
            [592., 820., 840., 72.],
            "Island",
            vec![label(
                "Changes",
                "1 addition · 1 removal",
                [20., 24., 350., 28.],
                13.,
                "Text",
            )],
        );
        self.instance(
            &format!("{mods}-review"),
            "secondary",
            &format!("{mods}-footer"),
            [480., 18.],
            json!({"Label":"Review changes"}),
        );
        self.instance(
            &format!("{mods}-save"),
            "primary",
            &format!("{mods}-footer"),
            [656., 18.],
            json!({"Label":"Create variant"}),
        );
    }

    fn sandbox_screen(&mut self, suffix: &str) {
        let sandbox = format!("Sandbox-{suffix}");
        self.sidebar(
            &sandbox,
            "Maps",
            8.,
            &[
                ("Campus", "Default: Metro EDD"),
                ("Garage", "Default: Residential ONT"),
                ("Basement", "Default: Business ONT"),
                ("Data Center", "Default: Aggregation EDD"),
            ],
        );
        self.surface(
            &format!("{sandbox}-title"),
            Some(&sandbox),
            [300., 72., 1132., 80.],
            "Island",
            vec![label(
                "Title",
                "New sandbox",
                [24., 24., 1080., 32.],
                20.,
                "Text",
            )],
        );
        self.surface(
            &format!("{sandbox}-content"),
            Some(&sandbox),
            [300., 160., 1132., 652.],
            "Island",
            vec![
                label(
                    "Title label",
                    "Save title",
                    [24., 24., 344., 24.],
                    13.,
                    "Text",
                ),
                label(
                    "Cash label",
                    "Starting cash (USD)",
                    [392., 24., 344., 24.],
                    13.,
                    "Text",
                ),
                label("Seed label", "Seed", [760., 24., 344., 24.], 13., "Text"),
                label("EDD", "EDD", [24., 144., 1000., 32.], 18., "Text"),
                label(
                    "Automatic",
                    "Start line: Metro Ethernet · 25 Gb/s",
                    [24., 300., 1000., 28.],
                    16.,
                    "Text",
                ),
                label(
                    "Upgrades",
                    "Available upgrades: 100 Gb/s peering · 200 Gb/s wavelength",
                    [24., 348., 1000., 28.],
                    14.,
                    "Muted",
                ),
            ],
        );
        for (i, value) in ["My Sandbox", "100000", "42"].into_iter().enumerate() {
            self.instance(
                &format!("{sandbox}-input-{i}"),
                "input-default",
                &format!("{sandbox}-content"),
                [24. + i as f64 * 368., 64.],
                json!({"Value":value}),
            );
        }
        for (i, name) in [
            "Residential ONT",
            "Business ONT",
            "Aggregation EDD",
            "Metro EDD",
            "Carrier EDD",
        ]
        .into_iter()
        .enumerate()
        {
            self.instance(
                &format!("{sandbox}-edd-{i}"),
                if i == 3 { "selected" } else { "secondary" },
                &format!("{sandbox}-content"),
                [24. + i as f64 * 184., 198.],
                json!({"Label":name}),
            );
        }
        self.surface(
            &format!("{sandbox}-footer"),
            Some(&sandbox),
            [300., 820., 1132., 72.],
            "Island",
            vec![label(
                "Native options",
                "4 maps · 5 EDD profiles · native options",
                [24., 24., 800., 24.],
                13.,
                "Muted",
            )],
        );
        self.instance(
            &format!("{sandbox}-create"),
            "primary",
            &format!("{sandbox}-footer"),
            [940., 18.],
            json!({"Label":"Create sandbox"}),
        );
    }

    fn settings_screen(&mut self, suffix: &str) {
        let settings = format!("Settings-{suffix}");
        self.sidebar(
            &settings,
            "Settings",
            8.,
            &[
                ("General", "Theme and previews"),
                ("Game & mods", "Installation and content"),
                ("Save protection", "Backups and safe variants"),
                ("About", "Version and credits"),
            ],
        );
        self.surface(
            &format!("{settings}-body"),
            Some(&settings),
            [300., 72., 1132., 820.],
            "Island",
            vec![label(
                "Page title",
                "General",
                [24., 20., 1080., 32.],
                20.,
                "Text",
            )],
        );
        for (i, (title, description)) in [
            ("Appearance", "Follow the system theme or choose your own."),
            ("Workshop previews", "Display cached images beside mods."),
            (
                "Savegame columns",
                "Resize the library to suit your screen.",
            ),
        ]
        .into_iter()
        .enumerate()
        {
            self.surface(
                &format!("{settings}-row-{i}"),
                Some(&format!("{settings}-body")),
                [24., 88. + i as f64 * 104., 1084., 88.],
                "Surface",
                vec![
                    label("Title", title, [16., 16., 700., 24.], 14., "Text"),
                    label(
                        "Description",
                        description,
                        [16., 50., 700., 24.],
                        12.,
                        "Muted",
                    ),
                ],
            );
            self.instance(
                &format!("{settings}-control-{i}"),
                if i == 0 { "select-closed" } else { "secondary" },
                &format!("{settings}-row-{i}"),
                [900., 26.],
                json!({"Label":if i==0{"System  ⌄"}else if i==1{"On"}else{"Reset widths"}}),
            );
        }
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<_> = std::env::args_os().skip(1).take(2).collect();
    if args.len() != 1 {
        return Err("Use noryx-design-blueprint OUTPUT.json".into());
    }
    let mut blueprint = Blueprint { steps: Vec::new() };
    blueprint.foundation();
    blueprint.components();
    blueprint.extra_components();
    blueprint.vector_icons();
    blueprint.screens("Dark", false);
    blueprint.screens("Light", true);
    blueprint.step("page.select", "show-proposal", json!({"index":2}));
    fs::write(
        PathBuf::from(&args[0]),
        serde_json::to_vec_pretty(&blueprint.steps)?,
    )?;
    Ok(())
}
