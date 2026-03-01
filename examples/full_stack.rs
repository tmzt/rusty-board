use rusty_board_server::{Request, Server};

fn main() -> std::result::Result<(), Box<dyn std::error::Error>> {
    env_logger::init();
    smol::block_on(async {
        // Start the server in the background
        let mut app = Server::new();
        app.at("/hello/:name").get(|req: Request<()>| async move {
            let name = req.param("name")?;
            Ok(format!("Hello, {}!", name))
        });

        smol::spawn(async move {
            if let Err(e) = app.listen("127.0.0.1:8081").await {
                eprintln!("Server error: {}", e);
            }
        })
        .detach();

        // Give the server a moment to bind
        smol::Timer::after(std::time::Duration::from_millis(100)).await;

        // Make a request with the client
        let resp = rusty_board_client::get("http://127.0.0.1:8081/hello/Alice").await?;
        let body = resp.body_string().await?;
        println!("{}", body);
        assert_eq!(body, "Hello, Alice!");
        println!("Full-stack test passed!");

        Ok(())
    })
}
