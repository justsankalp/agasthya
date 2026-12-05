mod gh;
mod i18n;
mod kn;
mod model;
mod search;
mod state;
mod sync;
mod util;
mod views;

fn main() {
    console_error_panic_hook::set_once();
    leptos::mount::mount_to_body(views::App);
}
