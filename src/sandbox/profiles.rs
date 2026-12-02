//! Extra native EDDs are instantiated by the installed SDK, never synthesized from guessed stats.
use super::*;

pub(super) fn additional(
    game: &Path,
    folder: &Path,
    lines: &[Value],
    options: &mut Options,
    progress: Reporter<'_>,
) -> Result<()> {
    let site = options
        .sites
        .iter()
        .max_by(|a, b| a.rack_depth_m.total_cmp(&b.rack_depth_m))
        .context("No map for native EDD discovery")?
        .id
        .clone();
    let pack = "com.noryx.toolbox.edd-profile";
    let mods = folder.join("profile-mods");
    let package = mods.join(pack);
    fs::create_dir_all(package.join("scenarios"))?;
    let manifest = json!({"manifest_version":1,"id":pack,"version":"0.0.1","api_version":"v1alpha1","api_minor":0,
        "game_version":">=0.1.0, <1.0.0","kind":["content"],"content":["scenarios"],"affects_gameplay":true});
    write_new(
        &package.join("manifest.json"),
        &serde_json::to_vec_pretty(&manifest)?,
    )?;
    for (index, (sku, line)) in [
        ("Carrier EDD", "Consumer Fibre"),
        ("MMR EDD", "Metro Ethernet"),
    ]
    .iter()
    .enumerate()
    {
        progress(&format!(
            "Reading native {sku}: ports, start line and compatible upgrades"
        ));
        let scenario = format!("{pack}:profile");
        let definition = format!(
            r#"ScenarioFile(id: "{scenario}", title: "EDD Profile", description: "Private SDK discovery", released: true,
            starting_site: Some({site}), include_standard_sites: true, starting_cash_dollars: 1000000.0,
            include_milestone1_customers: false, include_standard_triggers: false, include_standard_campaign_config: false,
            pre_built: [Edd(sku: {sku}, uplinks: [{line}])], rules: (wins: [], loses: [], triggers: []))"#,
            site = serde_json::to_string(&site)?,
            sku = serde_json::to_string(sku)?,
            line = serde_json::to_string(line)?
        );
        fs::write(package.join("scenarios/profile.ron"), definition)?;
        let job = folder.join(format!("extra-edd-{index}"));
        fs::create_dir(&job)?;
        let mut session = Session::profile(game, &job, &mods, &scenario, pack)?;
        session.boot(Value::Null, 7)?;
        let template = job.join("template.save");
        session.save(&template)?;
        let data = world(&template)?;
        fresh_equipment(&data)?;
        let edd = profile(&data, template, lines)?;
        ensure!(
            edd.name == *sku,
            "The installed game did not provide the requested native EDD"
        );
        if !options.edds.iter().any(|old| old.name == edd.name) {
            options.edds.push(edd);
        }
    }
    Ok(())
}
