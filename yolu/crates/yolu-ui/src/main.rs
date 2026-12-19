mod app;
mod theme;
mod views;

fn main() -> iced::Result {
    iced::application(app::App::boot, app::App::update, app::App::view)
        .title("悠律 YOLU · v0.1.5 复刻原型")
        .theme(app::App::theme)
        .subscription(app::App::subscription)
        .window(iced::window::Settings {
            size: iced::Size::new(412.0, 915.0),
            ..Default::default()
        })
        .antialiasing(true)
        .run()
}
