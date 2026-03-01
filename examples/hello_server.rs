use rusty_board_server::{Request, Result, Server};

fn main() -> Result<()> {
    env_logger::init();
    smol::block_on(async {
        let mut app = Server::new();
        app.at("/").get(|_req: Request<()>| async { Ok("Hello, World!") });
        app.at("/hello/:name").get(|req: Request<()>| async move {
            let name = req.param("name")?;
            Ok(format!("Hello, {}!", name))
        });

        println!("Listening on http://127.0.0.1:8080");
        app.listen("127.0.0.1:8080").await
    })
}
