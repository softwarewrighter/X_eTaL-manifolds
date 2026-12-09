fn main() {
    console_error_panic_hook::set_once();
    yew::Renderer::<grassmann_pca_web::app::App>::new().render();
}
