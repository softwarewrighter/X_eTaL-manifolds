fn main() {
    console_error_panic_hook::set_once();
    yew::Renderer::<topology_and_dimension_web::app::App>::new().render();
}
