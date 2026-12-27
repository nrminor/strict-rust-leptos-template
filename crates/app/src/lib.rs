//! Routes shared by the Axum server and the browser.

use greeting::greet;
use leptos::prelude::*;
use leptos_meta::{Stylesheet, Title, provide_meta_context};
use leptos_router::{
    StaticSegment,
    components::{Route, Router, Routes},
};

/// Render the application on the server or hydrate it in the browser.
#[must_use]
pub fn root() -> impl IntoView {
    provide_meta_context();
    view! {
        <Stylesheet id="leptos" href="/pkg/site.css"/>
        <Title text="Greetings"/>
        <Router>
            <main>
                <Routes fallback=|| "Page not found">
                    <Route path=StaticSegment("") view=Home/>
                    <Route path=StaticSegment("about") view=About/>
                </Routes>
            </main>
        </Router>
    }
}

#[component]
fn Home() -> impl IntoView {
    let name = RwSignal::new(String::from("Ada"));
    view! {
        <h1>{move || name.with(|value| greet(value))}</h1>
        <label>"Name "<input bind:value=name/></label>
        <p><a href="/about">"About this example"</a></p>
    }
}

#[component]
fn About() -> impl IntoView {
    view! {
        <h1>"About"</h1>
        <p>"A Leptos signal updates the greeting as you type."</p>
        <a href="/">"Home"</a>
    }
}
