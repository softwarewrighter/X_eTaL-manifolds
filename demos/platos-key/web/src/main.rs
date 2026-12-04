fn main() {
    console_error_panic_hook::set_once();
    yew::Renderer::<platos_key_web::app::App>::new().render();
}
