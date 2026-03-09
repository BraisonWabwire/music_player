slint::include_modules!();

fn main() {
    let app = MusicPlayer::new().unwrap();

    app.on_play(|| {
        println!("Play pressed");
    });

    app.on_next(|| {
        println!("Next track");
    });

    app.on_previous(|| {
        println!("Previous track");
    });

    app.run().unwrap();
}