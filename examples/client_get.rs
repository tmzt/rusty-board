use rusty_board_client::Result;

fn main() -> Result<()> {
    env_logger::init();
    smol::block_on(async {
        let resp = rusty_board_client::get("http://httpbin.org/get").await?;
        println!("Status: {}", resp.status());
        let body = resp.body_string().await?;
        println!("Body:\n{}", body);
        Ok(())
    })
}
