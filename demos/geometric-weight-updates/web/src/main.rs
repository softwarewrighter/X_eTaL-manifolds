fn main() {
    console_error_panic_hook::set_once();
    yew::Renderer::<geometric_weight_updates_web::app::App>::new().render();
}
