use bevy::input::InputPlugin;
use bevy::prelude::*;
use vivarium::VivariumPlugin;
use vivarium::config::SimScale;
use vivarium::nav_graph::NavGraph;

/// Headless app with only what an app built on `DefaultPlugins` would provide.
fn headless_app() -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default(), InputPlugin));
    app.init_asset::<Mesh>();
    app.init_asset::<StandardMaterial>();
    app.init_asset::<AudioSource>();
    app.insert_resource(NavGraph::new());
    app
}

/// The demos add only VivariumPlugin, so every resource its systems need must come with it.
#[test]
fn plugin_runs_without_app_supplied_sim_scale() {
    let mut app = headless_app();
    app.add_plugins(VivariumPlugin);

    app.update();
    app.update();

    assert!(app.world().get_resource::<SimScale>().is_some());
}

#[test]
fn plugin_keeps_sim_scale_set_before_it() {
    let mut app = headless_app();
    app.insert_resource(SimScale(4.0));
    app.add_plugins(VivariumPlugin);

    assert_eq!(app.world().resource::<SimScale>().0, 4.0);
}

#[test]
fn plugin_lets_app_set_sim_scale_after_it() {
    let mut app = headless_app();
    app.add_plugins(VivariumPlugin);
    app.insert_resource(SimScale(4.0));

    assert_eq!(app.world().resource::<SimScale>().0, 4.0);
}
