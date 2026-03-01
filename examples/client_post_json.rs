use rusty_board_client::{Client, Result};
use serde::Serialize;

#[derive(Serialize)]
struct Payload {
    name: String,
    value: i32,
}

fn main() -> Result<()> {
    env_logger::init();
    smol::block_on(async {
        let client = Client::new();
        let data = Payload {
            name: "test".into(),
            value: 42,
        };

        let resp = client
            .post("http://httpbin.org/post")?
            .body_json(&data)?
            .send()
            .await?;

        println!("Status: {}", resp.status());
        let body = resp.body_string().await?;
        println!("Body:\n{}", body);
        Ok(())
    })
}
