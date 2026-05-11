use http::Method;
use matchit::{Match, Router};
use std::collections::HashMap;

#[derive(Debug)]
pub struct MethodRouter<T> {
    by_method: HashMap<Method, Router<T>>,
}

impl<T> Default for MethodRouter<T> {
    fn default() -> Self {
        Self {
            by_method: HashMap::new(),
        }
    }
}

impl<T> MethodRouter<T> {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn insert(
        &mut self,
        method: Method,
        path: impl Into<String>,
        value: T,
    ) -> Result<(), matchit::InsertError> {
        self.by_method
            .entry(method)
            .or_insert_with(Router::new)
            .insert(path, value)
    }

    pub fn at<'a>(
        &'a self,
        method: &Method,
        path: &'a str,
    ) -> Result<Match<'a, 'a, &'a T>, MatchError> {
        let router = self
            .by_method
            .get(method)
            .ok_or(MatchError::MethodNotFound)?;

        router.at(path).map_err(MatchError::Path)
    }

    pub fn contains(&self, method: &Method, path: &str) -> bool {
        self.at(method, path).is_ok()
    }

    pub fn get(&mut self, path: impl Into<String>, value: T) -> Result<(), matchit::InsertError> {
        self.insert(Method::GET, path, value)
    }

    pub fn post(&mut self, path: impl Into<String>, value: T) -> Result<(), matchit::InsertError> {
        self.insert(Method::POST, path, value)
    }

    pub fn put(&mut self, path: impl Into<String>, value: T) -> Result<(), matchit::InsertError> {
        self.insert(Method::PUT, path, value)
    }

    pub fn patch(&mut self, path: impl Into<String>, value: T) -> Result<(), matchit::InsertError> {
        self.insert(Method::PATCH, path, value)
    }

    pub fn delete(&mut self, path: impl Into<String>, value: T) -> Result<(), matchit::InsertError> {
        self.insert(Method::DELETE, path, value)
    }

    pub fn options(&mut self, path: impl Into<String>, value: T) -> Result<(), matchit::InsertError> {
        self.insert(Method::OPTIONS, path, value)
    }

    pub fn head(&mut self, path: impl Into<String>, value: T) -> Result<(), matchit::InsertError> {
        self.insert(Method::HEAD, path, value)
    }
}

#[derive(Debug)]
pub enum MatchError {
    MethodNotFound,
    Path(matchit::MatchError),
}

#[macro_export]
macro_rules! define_routes {
    (
        $vis:vis $name:ident {
            $( $method:ident $path:literal ),+ $(,)?
        }
    ) => {
        $crate::define_routes! {
            $vis struct $name {
                $( $method $path ),+
            }
        }
    };
    (
        $vis:vis struct $name:ident {
            $( $method:ident $path:literal ),+ $(,)?
        }
    ) => {
        $vis struct $name {
            router: $crate::MethodRouter<()>,
        }

        impl Default for $name {
            fn default() -> Self {
                Self::new()
            }
        }

        impl $name {
            pub fn new() -> Self {
                let mut router = $crate::MethodRouter::new();
                $(
                    router
                        .insert(http::Method::$method, $path, ())
                        .expect("invalid route definition");
                )+
                Self { router }
            }

            pub fn contains(&self, method: &http::Method, path: &str) -> bool {
                self.router.contains(method, path)
            }
        }
    };
}

#[cfg(test)]
mod tests {
    use super::MethodRouter;
    use http::Method;

    #[test]
    fn method_aware_lookup_works() {
        let mut router = MethodRouter::new();
        router
            .post("/users/{user_id}/posts", "create_post")
            .unwrap();
        router
            .put("/users/{user_id}/posts/{post_id}", "replace_post")
            .unwrap();

        assert!(router.contains(&Method::POST, "/users/123/posts"));
        assert!(router.contains(&Method::PUT, "/users/123/posts/abc"));
        assert!(!router.contains(&Method::POST, "/users/123/posts/abc"));
        assert!(!router.contains(&Method::DELETE, "/users/123/posts/abc"));
    }

    #[test]
    fn can_extract_path_params() {
        let mut router = MethodRouter::new();
        router
            .delete("/users/{user_id}/posts/{post_id}", "delete_post")
            .unwrap();

        let matched = router.at(&Method::DELETE, "/users/555/posts/p-999").unwrap();

        assert_eq!(*matched.value, "delete_post");
        assert_eq!(matched.params.get("user_id"), Some("555"));
        assert_eq!(matched.params.get("post_id"), Some("p-999"));
    }

    #[test]
    fn unknown_method_bucket_does_not_match() {
        let mut router = MethodRouter::new();
        router.post("/x", 1u8).unwrap();

        assert!(!router.contains(&Method::PATCH, "/x"));
    }

    #[test]
    fn macro_builds_route_struct() {
        crate::define_routes! {
            ApiRoutes {
                POST "/users/{user_id}/posts",
                PUT "/users/{user_id}/posts/{post_id}",
                DELETE "/users/{user_id}/posts/{post_id}",
            }
        }

        let routes = ApiRoutes::new();

        assert!(routes.contains(&Method::POST, "/users/42/posts"));
        assert!(routes.contains(&Method::DELETE, "/users/42/posts/p-7"));
        assert!(!routes.contains(&Method::PUT, "/users/42/posts"));
    }
}
