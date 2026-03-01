use std::sync::atomic::{AtomicUsize, Ordering};

use rusty_board_server::{Request, Result, Server};

struct AppState {
    visit_count: AtomicUsize,
}

fn main() -> Result<()> {
    env_logger::init();
    smol::block_on(async {
        let state = AppState {
            visit_count: AtomicUsize::new(0),
        };

        let mut app = Server::with_state(state);
        app.at("/").get(|req: Request<AppState>| async move {
            let count = req.state().visit_count.fetch_add(1, Ordering::Relaxed) + 1;
            Ok(format!("Visit #{}", count))
        });

        println!("Listening on http://127.0.0.1:8080");
        app.listen("127.0.0.1:8080").await
    })
}
