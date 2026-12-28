//! Serve the shared application and its browser assets.

use app::root;
use axum::Router;
use leptos::prelude::*;
use leptos_axum::{LeptosRoutes, file_and_error_handler, generate_route_list};
use leptos_meta::MetaTags;
use tokio::net::TcpListener;

fn shell(options: LeptosOptions) -> impl IntoView {
    view! {
        <!DOCTYPE html>
        <html lang="en">
            <head>
                <meta charset="utf-8" />
                <meta name="viewport" content="width=device-width, initial-scale=1" />
                <AutoReload options=options.clone() />
                <HydrationScripts options />
                <MetaTags />
            </head>
            <body>{root()}</body>
        </html>
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn core::error::Error>> {
    let options = get_configuration(None)?.leptos_options;
    let listener = TcpListener::bind(options.site_addr).await?;
    let router = Router::new()
        .leptos_routes(&options, generate_route_list(root), {
            let options = options.clone();
            move || shell(options.clone())
        })
        .fallback(file_and_error_handler(shell))
        .with_state(options);
    axum::serve(listener, router).await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{generate_route_list, root};

    #[tokio::test]
    async fn axum_discovers_both_pages() {
        let routes = generate_route_list(root);
        for path in ["/", "/about"] {
            assert!(
                routes.iter().any(|route| route.path() == path),
                "missing {path}"
            );
        }
    }
}
