# matchit-method

Small method-aware routing wrapper on top of `matchit`.

It keeps `matchit`'s fast path matching, but lets you insert and query by HTTP method in one API.

## Demo API

```rust
use matchit_method::define_routes;
use http::Method;

define_routes! {
    AppRoutes {
        POST "/users/{user_id}/posts",
        PUT "/users/{user_id}/posts/{post_id}",
        DELETE "/users/{user_id}/posts/{post_id}",
    }
}

let r = AppRoutes::new();

assert!(r.contains(&Method::POST, "/users/123/posts"));
assert!(!r.contains(&Method::POST, "/users/123/posts/abc"));
```

See `examples/basic.rs` for a complete example.

## Run

```bash
cargo test
cargo run --example basic
```
