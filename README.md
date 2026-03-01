# Rusty Board

Ergonomic HTTP server and client for Rust, powered by [smol](https://github.com/smol-rs/smol) and [hyper](https://hyper.rs) 1.x.

## Background

The Rust async ecosystem originally offered two approachable HTTP libraries: [Tide](https://github.com/http-rs/tide) for servers and [Surf](https://github.com/http-rs/surf) for clients. Both were developed under the [http-rs](https://github.com/http-rs) organization and provided clean, intuitive APIs that made writing HTTP services and making requests straightforward.

Unfortunately, both projects have been effectively abandoned. Tide's last release was in 2021, and Surf's in 2022. Their underlying runtime, [async-std](https://github.com/async-rs/async-std), has similarly stalled. Meanwhile, the broader ecosystem has moved forward — hyper released its 1.0, and the async-std team's own successor effort converged into the **smol** family of crates.

**Rusty Board** fills this gap by providing tide-like and surf-like APIs on top of modern, actively maintained foundations:

- **[smol](https://crates.io/crates/smol)** — a small, fast async runtime composed of modular crates (`async-io`, `async-net`, `async-executor`, etc.). It's the spiritual successor to async-std, built by many of the same contributors, but with a leaner design.
- **[hyper](https://crates.io/crates/hyper) 1.x** — the de facto low-level HTTP implementation in Rust, now with a stable 1.0 API.
- **[smol-hyper](https://crates.io/crates/smol-hyper)** — the bridge between the two, providing `hyper::rt` trait implementations for smol's I/O types.

The result is a thin abstraction that gives you the ergonomics of Tide and Surf without the heavy framework overhead, and without depending on abandoned crates.

## Crates

| Crate | Description |
|---|---|
| `rusty-board-server` | Tide-like HTTP server with routing, middleware, and shared state |
| `rusty-board-client` | Surf-like HTTP client with a fluent request builder |

## Server Examples

### Hello World

```rust
use rusty_board_server::{Request, Result, Server};

fn main() -> Result<()> {
    smol::block_on(async {
        let mut app = Server::new();
        app.at("/").get(|_req: Request<()>| async { Ok("Hello, World!") });
        app.at("/hello/:name").get(|req: Request<()>| async move {
            let name = req.param("name")?;
            Ok(format!("Hello, {}!", name))
        });

        app.listen("127.0.0.1:8080").await
    })
}
```

### Shared State

Handlers can access shared application state through `req.state()`. The state is wrapped in an `Arc` internally, so it's cheaply cloneable across connections.

```rust
use std::sync::atomic::{AtomicUsize, Ordering};
use rusty_board_server::{Request, Result, Server};

struct AppState {
    visit_count: AtomicUsize,
}

fn main() -> Result<()> {
    smol::block_on(async {
        let state = AppState {
            visit_count: AtomicUsize::new(0),
        };

        let mut app = Server::with_state(state);
        app.at("/").get(|req: Request<AppState>| async move {
            let count = req.state().visit_count.fetch_add(1, Ordering::Relaxed) + 1;
            Ok(format!("Visit #{}", count))
        });

        app.listen("127.0.0.1:8080").await
    })
}
```

### Routing

Routes support path parameters with `:param` syntax. Static segments take priority over dynamic ones.

```rust
app.at("/users/:id").get(get_user).post(create_user);
app.at("/files/:path").get(serve_file);
```

### Responses

Handlers return `Result<impl IntoResponse>`. Many types implement `IntoResponse` out of the box:

```rust
// &str / String
Ok("Hello!")

// Status code
Ok(StatusCode::NOT_FOUND)

// Status + body
Ok((StatusCode::CREATED, "Resource created"))

// Unit (200 OK with empty body)
Ok(())

// Full Response for complete control
Ok(http::Response::builder()
    .status(200)
    .header("x-custom", "value")
    .body(full_body("custom response"))?)
```

## Client Examples

### Simple GET

```rust
use rusty_board_client::Result;

fn main() -> Result<()> {
    smol::block_on(async {
        let resp = rusty_board_client::get("http://httpbin.org/get").await?;
        println!("Status: {}", resp.status());
        let body = resp.body_string().await?;
        println!("{}", body);
        Ok(())
    })
}
```

### POST with JSON

```rust
use rusty_board_client::{Client, Result};
use serde::Serialize;

#[derive(Serialize)]
struct Payload {
    name: String,
    value: i32,
}

fn main() -> Result<()> {
    smol::block_on(async {
        let client = Client::new();
        let data = Payload { name: "test".into(), value: 42 };

        let resp = client
            .post("http://httpbin.org/post")?
            .body_json(&data)?
            .send()
            .await?;

        println!("Status: {}", resp.status());
        Ok(())
    })
}
```

### Response Body

The `Response` type provides consuming methods for reading the body:

```rust
let resp = rusty_board_client::get("http://example.com/api").await?;

// As raw bytes
let bytes = resp.body_bytes().await?;

// As a string
let text = resp.body_string().await?;

// Deserialized from JSON
let data: MyType = resp.body_json().await?;
```

## Full Stack

Both crates work together naturally. Here's a server and client running in the same process:

```rust
use rusty_board_server::{Request, Server};

fn main() -> std::result::Result<(), Box<dyn std::error::Error>> {
    smol::block_on(async {
        let mut app = Server::new();
        app.at("/hello/:name").get(|req: Request<()>| async move {
            let name = req.param("name")?;
            Ok(format!("Hello, {}!", name))
        });

        smol::spawn(async move {
            app.listen("127.0.0.1:8081").await.unwrap();
        }).detach();

        smol::Timer::after(std::time::Duration::from_millis(100)).await;

        let resp = rusty_board_client::get("http://127.0.0.1:8081/hello/Alice").await?;
        let body = resp.body_string().await?;
        println!("{}", body); // "Hello, Alice!"
        Ok(())
    })
}
```

## Running the Examples

```sh
# Server (then curl http://127.0.0.1:8080/ in another terminal)
cargo run --example hello_server

# Server with shared state
cargo run --example server_with_state

# Client GET request
cargo run --example client_get

# Client POST with JSON
cargo run --example client_post_json

# Server + client in one process
cargo run --example full_stack
```

## Current Limitations

This is an early v0.1 with a deliberately minimal scope:

- **HTTP/1.1 only** — no HTTP/2 yet (hyper supports it; wiring it in is straightforward)
- **No TLS** — plain HTTP only. TLS can be added by wrapping the TCP stream before passing it to hyper
- **No connection pooling** — the client opens a new TCP connection per request
- **No streaming bodies** — request/response bodies are fully buffered

These are all additive improvements that can be made without breaking the existing API.

## License

MIT
