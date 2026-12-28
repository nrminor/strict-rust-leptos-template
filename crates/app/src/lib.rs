//! Routes shared by the Axum server and the browser.

use leptos::prelude::*;
use leptos_meta::{Link, Stylesheet, Title, provide_meta_context};
use leptos_router::{
    StaticSegment,
    components::{Route, Router, Routes},
};

/// Render the application on the server or hydrate it in the browser.
#[must_use]
pub fn root() -> impl IntoView {
    provide_meta_context();
    view! {
        <Stylesheet id="leptos" href="/pkg/site.css" />
        <Title text="Welcome to Leptos" />
        <Link rel="icon" href="/favicon.ico" />
        <Router>
            <main>
                <Routes fallback=|| "Page not found">
                    <Route path=StaticSegment("") view=Home />
                    <Route path=StaticSegment("about") view=About />
                </Routes>
            </main>
        </Router>
    }
}

#[component]
fn Home() -> impl IntoView {
    let count = RwSignal::new(0_u32);
    view! {
        <h1>"Welcome to Leptos!"</h1>
        <button on:click=move |_| {
            count.update(|n| *n = n.saturating_add(1));
        }>"Click Me: " {count}</button>
        <p>
            <a href="/about">"About this example"</a>
        </p>
    }
}

#[component]
fn About() -> impl IntoView {
    view! {
        <h1>"About"</h1>
        <p>"Axum renders the page and Leptos hydrates the counter in the browser."</p>
        <a href="/">"Home"</a>
    }
}
