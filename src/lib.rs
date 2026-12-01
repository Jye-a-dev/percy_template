pub mod components;
pub mod config;
pub mod features;
pub mod utils;

use percy_dom::PercyDom;

use crate::features::example::components::render_home_page;
use crate::features::example::services::ExampleStore;

/// Thin entry point that mounts the Percy Virtual DOM into `#app`.
pub fn run() {
    console_error_panic_hook::set_once();

    let window = web_sys::window().expect("window should be available in browser");
    let document = window
        .document()
        .expect("document should be available in browser");
    let mount_node = document
        .get_element_by_id("app")
        .expect("#app mount element should exist in index.html");

    let store = ExampleStore::new();
    let initial_vdom = render_home_page(&store);
    let pdom = PercyDom::new_replace_mount(initial_vdom, mount_node);
    store.attach_pdom(pdom);
}
