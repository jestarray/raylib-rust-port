use raylib::handle::{RaylibBuilder, RaylibDraw};
use raylib::rcolors::{DARKGRAY, LIGHTGRAY, RAYWHITE};
use raylib::sdl::window_should_close;

fn main() {
    env_logger::init_from_env(env_logger::Env::default().filter_or("MY_LOG_LEVEL", "info"));
    let screen_width = 800;
    let screen_height = 450;

    let mut rl = RaylibBuilder::default()
        .size(screen_width, screen_height)
        .title("raylib-rs [text] example - default font")
        .build();

    raylib::core::set_target_fps(60);

    while !window_should_close() {
        let mut d = rl.begin_drawing();
        d.clear_background(RAYWHITE);

        d.draw_text(
            "Congratulations! You created your first window!",
            190,
            200,
            20,
            LIGHTGRAY,
        );
        d.draw_text(
            "This text is drawn with the default font!",
            240,
            240,
            20,
            DARKGRAY,
        );
    }
}
