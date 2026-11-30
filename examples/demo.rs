use raylib::handle::{RaylibBuilder, RaylibDraw};
use raylib::rcolors::{BLUE, GREEN, RED};
use raylib::rlgl;
use raylib::sdl::window_should_close;

fn main() {
    env_logger::init_from_env(env_logger::Env::default().filter_or("MY_LOG_LEVEL", "info"));

    let mut rl = RaylibBuilder::default()
        .size(640, 480)
        .title("raylib-rs - MVP Demo")
        .build();

    // rlgl is not wrapped by `raylib::safe` yet, so this single call stays unsafe.
    unsafe { rlgl::rlCheckErrors() };

    while !window_should_close() {
        let mut d = rl.begin_drawing();
        d.clear_background(RED);
        d.draw_rectangle(100, 100, 200, 150, RED);
        d.draw_circle(400, 225, 50.0, BLUE);
        d.draw_line(0, 0, 800, 450, GREEN);
    }
}
