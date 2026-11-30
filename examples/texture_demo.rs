use raylib::handle::{RaylibBuilder, RaylibDraw};
use raylib::rcolors::{BLUE, WHITE, YELLOW};
use raylib::sdl::window_should_close;
use raylib::textures::load_texture;

fn main() {
    env_logger::init_from_env(env_logger::Env::default().filter_or("MY_LOG_LEVEL", "info"));
    let screen_width = 800;
    let screen_height = 450;

    let mut rl = RaylibBuilder::default()
        .size(screen_width, screen_height)
        .title("raylib-rs [textures] example - texture loading and drawing")
        .build();

    // Load texture from image
    let texture = load_texture("robot.png");

    raylib::core::set_target_fps(60);

    while !window_should_close() {
        let mut d = rl.begin_drawing();
        d.clear_background(BLUE);

        d.draw_circle(20, 20, 30.0, YELLOW);
        d.draw_texture(
            &texture,
            screen_width / 2 - texture.width / 2,
            screen_height / 2 - texture.height / 2,
            WHITE,
        );
    }
}
