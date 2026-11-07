//! Explicit real-controller acceptance. Ordinary tests never launch Java.
#[path = "support/live_jenkins.rs"]
mod live;

#[test]
fn runtime_preflight_rejects_missing_inputs_and_unverified_archives() {
    assert_eq!(
        live::Runtime::from_inputs(None, None).err(),
        Some("set RJT_LIVE_JAVA and RJT_LIVE_WAR")
    );
    let root = tempfile::tempdir().unwrap();
    let java = root.path().join("java");
    let war = root.path().join("jenkins.war");
    assert_eq!(
        live::Runtime::validate(&java, &war).err(),
        Some("Java executable is unavailable")
    );
    std::fs::write(&java, b"not executed").unwrap();
    assert_eq!(
        live::Runtime::validate(&java, &war).err(),
        Some("Jenkins WAR is unavailable")
    );
    std::fs::write(&war, b"not a verified controller").unwrap();
    assert_eq!(
        live::Runtime::validate(&java, &war).err(),
        Some("Jenkins WAR digest differs from the pin")
    );
}

#[test]
#[ignore = "requires explicit RJT_LIVE_JAVA/RJT_LIVE_WAR; owns disposable real Jenkins and synthetic builds"]
fn owned_real_jenkins_core_acceptance() {
    let runtime = live::Runtime::from_inputs(
        std::env::var_os("RJT_LIVE_JAVA"),
        std::env::var_os("RJT_LIVE_WAR"),
    )
    .expect("verified local runtime required");
    live::acceptance(runtime);
}

#[test]
fn plugin_preflight_rejects_missing_and_mismatched_allowlisted_archives() {
    assert_eq!(
        live::PluginSet::from_input(None).err(),
        Some("set RJT_LIVE_PLUGINS for the plugin profile")
    );
    let root = tempfile::tempdir().unwrap();
    assert_eq!(
        live::PluginSet::validate(root.path()).err(),
        Some("pinned plugin archive is unavailable")
    );
    std::fs::write(root.path().join("asm-api.jpi"), b"unverified plugin").unwrap();
    assert_eq!(
        live::PluginSet::validate(root.path()).err(),
        Some("plugin archive digest differs from pin")
    );
}

#[test]
#[ignore = "requires explicit verified Java/WAR/plugin directory; owns real plugin hierarchy fixture"]
fn owned_real_jenkins_plugin_discovery_acceptance() {
    let runtime = live::Runtime::from_inputs(
        std::env::var_os("RJT_LIVE_JAVA"),
        std::env::var_os("RJT_LIVE_WAR"),
    )
    .expect("verified local runtime required");
    let plugins = live::PluginSet::from_input(std::env::var_os("RJT_LIVE_PLUGINS"))
        .expect("verified plugin directory required");
    live::plugin_acceptance(runtime, plugins);
}

#[test]
fn permission_profile_requires_its_explicit_verified_plugin_input() {
    assert_eq!(
        live::PluginSet::permissions_from_input(None).err(),
        Some("set RJT_LIVE_PLUGINS for the permission profile")
    );
    let root = tempfile::tempdir().unwrap();
    assert_eq!(
        live::PluginSet::permissions_validate(root.path()).err(),
        Some("pinned plugin archive is unavailable")
    );
}

#[test]
#[ignore = "requires explicit verified runtime/permission plugins; owns scoped-role controller and revoke/restore controls"]
fn owned_real_jenkins_permission_acceptance() {
    let runtime = live::Runtime::from_inputs(
        std::env::var_os("RJT_LIVE_JAVA"),
        std::env::var_os("RJT_LIVE_WAR"),
    )
    .expect("verified local runtime required");
    let plugins = live::PluginSet::permissions_from_input(std::env::var_os("RJT_LIVE_PLUGINS"))
        .expect("verified permission plugins required");
    live::permission_acceptance(runtime, plugins);
}

#[test]
fn permission_manifest_adds_matrix_without_changing_hierarchy_pins() {
    let hierarchy: serde_json::Value =
        serde_json::from_str(include_str!("fixtures/jenkins-plugins.json")).unwrap();
    let permissions: serde_json::Value =
        serde_json::from_str(include_str!("fixtures/jenkins-permissions.json")).unwrap();
    let shared = permissions["plugins"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|pin| pin["id"] != "matrix-auth")
        .cloned()
        .collect::<Vec<_>>();
    assert_eq!(&shared, hierarchy["plugins"].as_array().unwrap());
    let matrix = permissions["plugins"]
        .as_array()
        .unwrap()
        .iter()
        .find(|pin| pin["id"] == "matrix-auth")
        .unwrap();
    assert_eq!(matrix["version"], "3.3");
    assert!(
        permissions["roots"]
            .as_array()
            .unwrap()
            .contains(&serde_json::json!("matrix-auth"))
    );
}
