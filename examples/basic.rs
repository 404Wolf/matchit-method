use http::Method;
use matchit_method::define_routes;

define_routes! {
    AppRoutes {
        POST "/users/{user_id}/posts",
        PUT "/users/{user_id}/posts/{post_id}",
        DELETE "/users/{user_id}/posts/{post_id}",
    }
}

fn main() {
    let routes = AppRoutes::new();

    assert!(routes.contains(&Method::POST, "/users/123/posts"));
    assert!(routes.contains(&Method::DELETE, "/users/123/posts/p-1"));
    assert!(!routes.contains(&Method::PUT, "/users/123/posts"));

    println!("route checks passed");
}
