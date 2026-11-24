//! Reusable HTML snippets (`snippets`): the fragments a bot starts a section from instead of
//! writing one from nothing. Every fragment is plain HTML that reads the design tokens a system
//! already defines (`var(--color-accent)`, `var(--space-inset)`), so the same hero or pricing table
//! looks right in whatever system the bot follows. Static data only: a snippet changes what a bot
//! writes, never what a saved bot means, and no client has to know the list.
//!
//! `snippets {query?}` searches the catalog by substring over its id, name, description and HTML, so
//! a bot can ask for "pricing" or "empty state" and get the matching fragments back.

use anyhow::{Result, bail};
use serde::Serialize;
use serde_json::{Value, json};

pub const METHODS: &[&str] = &["snippets"];

/// One fragment: what it is called, when to use it and the HTML to start from.
#[derive(Clone, Copy, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Snippet {
    pub id: &'static str,
    pub name: &'static str,
    /// When this fragment fits, in one sentence.
    pub description: &'static str,
    /// Plain HTML that reads the system's token variables.
    pub html: &'static str,
}

/// The snippets this host ships.
pub const SNIPPETS: &[Snippet] = &[
    Snippet {
        id: "hero",
        name: "Centered hero",
        description: "Open a page with one promise, a supporting sentence and a single action.",
        html: r#"<section style="padding: var(--space-section, 40px) var(--space-inset, 20px); text-align: center; background: var(--color-background); color: var(--color-text)">
  <p style="margin: 0 0 var(--space-base, 8px); font: 600 13px/1.2 var(--font-body); letter-spacing: .08em; text-transform: uppercase; color: var(--color-text-secondary, var(--color-text))">New</p>
  <h1 style="max-width: 20ch; margin: 0 auto var(--space-inset, 20px); font-family: var(--font-heading); font-size: clamp(32px, 5vw, 56px); line-height: 1.05; letter-spacing: var(--tracking-heading, -0.02em)">The one sentence that says what this is</h1>
  <p style="max-width: 52ch; margin: 0 auto var(--space-section, 32px); font-size: var(--text-body-size, 15px); line-height: var(--text-body-leading, 1.55); color: var(--color-text-secondary, var(--color-text))">A supporting sentence with the one benefit that matters.</p>
  <a href="/start" style="display: inline-flex; align-items: center; justify-content: center; min-height: 44px; padding: 12px 24px; border-radius: var(--radius-md, 10px); background: var(--color-accent); color: var(--color-on-accent, var(--color-background)); font: 600 15px var(--font-body); text-decoration: none">Start free</a>
</section>"#,
    },
    Snippet {
        id: "hero-split",
        name: "Split hero",
        description: "Put the promise beside a product shot, a card or a short form.",
        html: r#"<section style="display: grid; grid-template-columns: repeat(auto-fit, minmax(280px, 1fr)); gap: var(--space-section, 32px); align-items: center; padding: var(--space-section, 40px) var(--space-inset, 20px); background: var(--color-background); color: var(--color-text)">
  <div>
    <h1 style="margin: 0 0 var(--space-inset, 20px); font-family: var(--font-heading); font-size: clamp(30px, 4vw, 48px); line-height: 1.08; letter-spacing: var(--tracking-heading, -0.02em)">A promise a reader can repeat after one look</h1>
    <p style="margin: 0 0 var(--space-section, 32px); font-size: var(--text-body-size, 15px); line-height: var(--text-body-leading, 1.55); color: var(--color-text-secondary, var(--color-text))">One sentence on how it works and who it is for.</p>
    <a href="/start" style="display: inline-flex; align-items: center; justify-content: center; min-height: 44px; padding: 12px 24px; border-radius: var(--radius-md, 10px); background: var(--color-accent); color: var(--color-on-accent, var(--color-background)); font: 600 15px var(--font-body); text-decoration: none">Get started</a>
  </div>
  <div style="min-height: 240px; padding: var(--space-inset, 20px); border-radius: var(--radius-lg, 12px); background: var(--color-surface); color: var(--color-on-surface, var(--color-text))">A screenshot, demo or short form goes here.</div>
</section>"#,
    },
    Snippet {
        id: "nav",
        name: "Top navigation",
        description: "A header with the brand, a few links and the primary action.",
        html: r#"<header style="display: flex; flex-wrap: wrap; gap: var(--space-inset, 20px); align-items: center; justify-content: space-between; padding: var(--space-inset, 20px) var(--space-inset, 20px); background: var(--color-background); color: var(--color-text)">
  <a href="/" style="display: inline-flex; align-items: center; min-height: 44px; font: 600 16px var(--font-heading); color: var(--color-text); text-decoration: none">Brand</a>
  <nav aria-label="Main" style="display: flex; flex-wrap: wrap; gap: var(--space-inset, 20px)">
    <a href="/product" style="display: inline-flex; align-items: center; min-height: 44px; font: 15px var(--font-body); color: var(--color-text-secondary, var(--color-text)); text-decoration: none">Product</a>
    <a href="/pricing" style="display: inline-flex; align-items: center; min-height: 44px; font: 15px var(--font-body); color: var(--color-text-secondary, var(--color-text)); text-decoration: none">Pricing</a>
    <a href="/docs" style="display: inline-flex; align-items: center; min-height: 44px; font: 15px var(--font-body); color: var(--color-text-secondary, var(--color-text)); text-decoration: none">Docs</a>
  </nav>
  <a href="/start" style="display: inline-flex; align-items: center; justify-content: center; min-height: 44px; padding: 10px 18px; border-radius: var(--radius-md, 10px); background: var(--color-accent); color: var(--color-on-accent, var(--color-background)); font: 600 15px var(--font-body); text-decoration: none">Start free</a>
</header>"#,
    },
    Snippet {
        id: "footer",
        name: "Footer",
        description: "Close a page with grouped links, a short line and the legal note.",
        html: r#"<footer style="padding: var(--space-section, 40px) var(--space-inset, 20px); background: var(--color-surface); color: var(--color-on-surface, var(--color-text))">
  <div style="display: grid; grid-template-columns: repeat(auto-fit, minmax(160px, 1fr)); gap: var(--space-section, 32px)">
    <div>
      <p style="margin: 0 0 var(--space-base, 8px); font: 600 15px var(--font-heading)">Brand</p>
      <p style="margin: 0; font-size: var(--text-body-size, 15px); line-height: var(--text-body-leading, 1.55); color: var(--color-text-secondary, var(--color-on-surface, var(--color-text)))">One line about what it does.</p>
    </div>
    <nav aria-label="Product" style="display: grid; gap: var(--space-base, 8px)">
      <a href="/product" style="display: inline-flex; align-items: center; min-height: 44px; font: 15px var(--font-body); color: inherit; text-decoration: none">Product</a>
      <a href="/pricing" style="display: inline-flex; align-items: center; min-height: 44px; font: 15px var(--font-body); color: inherit; text-decoration: none">Pricing</a>
    </nav>
    <nav aria-label="Company" style="display: grid; gap: var(--space-base, 8px)">
      <a href="/about" style="display: inline-flex; align-items: center; min-height: 44px; font: 15px var(--font-body); color: inherit; text-decoration: none">About</a>
      <a href="/contact" style="display: inline-flex; align-items: center; min-height: 44px; font: 15px var(--font-body); color: inherit; text-decoration: none">Contact</a>
    </nav>
  </div>
  <p style="margin: var(--space-section, 32px) 0 0; font-size: 13px; color: var(--color-text-secondary, var(--color-on-surface, var(--color-text)))">Copyright and the legal note.</p>
</footer>"#,
    },
    Snippet {
        id: "pricing",
        name: "Pricing table",
        description: "Compare three plans side by side, with the recommended one marked.",
        html: r#"<section style="padding: var(--space-section, 40px) var(--space-inset, 20px); background: var(--color-background); color: var(--color-text)">
  <h2 style="margin: 0 0 var(--space-section, 32px); font-family: var(--font-heading); font-size: clamp(26px, 3vw, 36px); line-height: 1.15">Simple pricing</h2>
  <div style="display: grid; grid-template-columns: repeat(auto-fit, minmax(240px, 1fr)); gap: var(--space-inset, 20px)">
    <section style="display: grid; align-content: start; gap: var(--space-inset, 20px); padding: var(--space-inset, 20px); border-radius: var(--radius-lg, 12px); background: var(--color-surface); color: var(--color-on-surface, var(--color-text))">
      <h3 style="margin: 0; font: 600 18px var(--font-heading)">Starter</h3>
      <p style="margin: 0; font: 600 32px/1 var(--font-heading)">$9<span style="font: 400 14px var(--font-body); color: var(--color-text-secondary, inherit)"> / month</span></p>
      <ul style="display: grid; gap: var(--space-base, 8px); margin: 0; padding: 0; list-style: none; font-size: var(--text-body-size, 15px); line-height: var(--text-body-leading, 1.55)">
        <li>One project</li>
        <li>Community support</li>
      </ul>
      <a href="/start?plan=starter" style="display: inline-flex; align-items: center; justify-content: center; min-height: 44px; padding: 10px 18px; border-radius: var(--radius-md, 10px); background: var(--color-accent); color: var(--color-on-accent, var(--color-background)); font: 600 15px var(--font-body); text-decoration: none">Choose Starter</a>
    </section>
    <section aria-label="Recommended" style="display: grid; align-content: start; gap: var(--space-inset, 20px); padding: var(--space-inset, 20px); border-radius: var(--radius-lg, 12px); background: var(--color-surface); color: var(--color-on-surface, var(--color-text))">
      <h3 style="margin: 0; font: 600 18px var(--font-heading)">Team</h3>
      <p style="margin: 0; font: 600 32px/1 var(--font-heading)">$29<span style="font: 400 14px var(--font-body); color: var(--color-text-secondary, inherit)"> / month</span></p>
      <ul style="display: grid; gap: var(--space-base, 8px); margin: 0; padding: 0; list-style: none; font-size: var(--text-body-size, 15px); line-height: var(--text-body-leading, 1.55)">
        <li>Unlimited projects</li>
        <li>Shared library</li>
        <li>Priority support</li>
      </ul>
      <a href="/start?plan=team" style="display: inline-flex; align-items: center; justify-content: center; min-height: 44px; padding: 10px 18px; border-radius: var(--radius-md, 10px); background: var(--color-accent); color: var(--color-on-accent, var(--color-background)); font: 600 15px var(--font-body); text-decoration: none">Choose Team</a>
    </section>
    <section style="display: grid; align-content: start; gap: var(--space-inset, 20px); padding: var(--space-inset, 20px); border-radius: var(--radius-lg, 12px); background: var(--color-surface); color: var(--color-on-surface, var(--color-text))">
      <h3 style="margin: 0; font: 600 18px var(--font-heading)">Enterprise</h3>
      <p style="margin: 0; font: 600 32px/1 var(--font-heading)">Custom</p>
      <ul style="display: grid; gap: var(--space-base, 8px); margin: 0; padding: 0; list-style: none; font-size: var(--text-body-size, 15px); line-height: var(--text-body-leading, 1.55)">
        <li>SSO and audit log</li>
        <li>A named contact</li>
      </ul>
      <a href="/contact" style="display: inline-flex; align-items: center; justify-content: center; min-height: 44px; padding: 10px 18px; border-radius: var(--radius-md, 10px); background: var(--color-accent); color: var(--color-on-accent, var(--color-background)); font: 600 15px var(--font-body); text-decoration: none">Talk to us</a>
    </section>
  </div>
</section>"#,
    },
    Snippet {
        id: "kpi-row",
        name: "KPI row",
        description: "Put three or four numbers in a row, each with a unit, a label and a change.",
        html: r#"<section style="display: grid; grid-template-columns: repeat(auto-fit, minmax(180px, 1fr)); gap: var(--space-inset, 20px); padding: var(--space-inset, 20px); background: var(--color-background); color: var(--color-text)">
  <article style="padding: var(--space-inset, 20px); border-radius: var(--radius-lg, 12px); background: var(--color-surface); color: var(--color-on-surface, var(--color-text))">
    <p style="margin: 0 0 var(--space-base, 8px); font: 500 13px var(--font-body); color: var(--color-text-secondary, inherit)">Active users</p>
    <p style="margin: 0; font: 600 32px/1.1 var(--font-heading)">12,480</p>
    <p style="margin: var(--space-base, 8px) 0 0; font: 13px var(--font-body); color: var(--color-accent)">+8.2% vs last week</p>
  </article>
  <article style="padding: var(--space-inset, 20px); border-radius: var(--radius-lg, 12px); background: var(--color-surface); color: var(--color-on-surface, var(--color-text))">
    <p style="margin: 0 0 var(--space-base, 8px); font: 500 13px var(--font-body); color: var(--color-text-secondary, inherit)">Revenue</p>
    <p style="margin: 0; font: 600 32px/1.1 var(--font-heading)">$48.2k</p>
    <p style="margin: var(--space-base, 8px) 0 0; font: 13px var(--font-body); color: var(--color-text-secondary, inherit)">Target $50k</p>
  </article>
  <article style="padding: var(--space-inset, 20px); border-radius: var(--radius-lg, 12px); background: var(--color-surface); color: var(--color-on-surface, var(--color-text))">
    <p style="margin: 0 0 var(--space-base, 8px); font: 500 13px var(--font-body); color: var(--color-text-secondary, inherit)">Open tickets</p>
    <p style="margin: 0; font: 600 32px/1.1 var(--font-heading)">23</p>
    <p style="margin: var(--space-base, 8px) 0 0; font: 13px var(--font-body); color: var(--color-warning, var(--color-text-secondary, inherit))">4 older than a day</p>
  </article>
</section>"#,
    },
    Snippet {
        id: "stats-band",
        name: "Stats band",
        description: "Show three proof numbers in one quiet band between sections.",
        html: r#"<section style="display: grid; grid-template-columns: repeat(auto-fit, minmax(160px, 1fr)); gap: var(--space-inset, 20px); padding: var(--space-section, 40px) var(--space-inset, 20px); background: var(--color-surface); color: var(--color-on-surface, var(--color-text)); text-align: center">
  <div>
    <p style="margin: 0; font: 600 36px/1 var(--font-heading)">99.9%</p>
    <p style="margin: var(--space-base, 8px) 0 0; font: 13px var(--font-body); color: var(--color-text-secondary, inherit)">Uptime this quarter</p>
  </div>
  <div>
    <p style="margin: 0; font: 600 36px/1 var(--font-heading)">2.1s</p>
    <p style="margin: var(--space-base, 8px) 0 0; font: 13px var(--font-body); color: var(--color-text-secondary, inherit)">Median page load</p>
  </div>
  <div>
    <p style="margin: 0; font: 600 36px/1 var(--font-heading)">140+</p>
    <p style="margin: var(--space-base, 8px) 0 0; font: 13px var(--font-body); color: var(--color-text-secondary, inherit)">Teams shipping with it</p>
  </div>
</section>"#,
    },
    Snippet {
        id: "timeline",
        name: "Timeline",
        description: "Walk through steps, milestones or a project's history in order.",
        html: r#"<section style="padding: var(--space-section, 40px) var(--space-inset, 20px); background: var(--color-background); color: var(--color-text)">
  <h2 style="margin: 0 0 var(--space-section, 32px); font-family: var(--font-heading); font-size: clamp(24px, 3vw, 32px)">How it works</h2>
  <ol style="display: grid; gap: var(--space-inset, 20px); margin: 0; padding: 0; list-style: none">
    <li style="display: grid; grid-template-columns: 20px 1fr; gap: var(--space-inset, 20px)">
      <span aria-hidden="true" style="width: 12px; height: 12px; margin-top: 6px; border-radius: 50%; background: var(--color-accent)"></span>
      <div>
        <h3 style="margin: 0; font: 600 16px var(--font-heading)">Connect the workspace</h3>
        <p style="margin: var(--space-base, 8px) 0 0; font-size: var(--text-body-size, 15px); line-height: var(--text-body-leading, 1.55); color: var(--color-text-secondary, var(--color-text))">Say what to watch and who it is for.</p>
      </div>
    </li>
    <li style="display: grid; grid-template-columns: 20px 1fr; gap: var(--space-inset, 20px)">
      <span aria-hidden="true" style="width: 12px; height: 12px; margin-top: 6px; border-radius: 50%; background: var(--color-accent)"></span>
      <div>
        <h3 style="margin: 0; font: 600 16px var(--font-heading)">Set the brief</h3>
        <p style="margin: var(--space-base, 8px) 0 0; font-size: var(--text-body-size, 15px); line-height: var(--text-body-leading, 1.55); color: var(--color-text-secondary, var(--color-text))">The first artifact arrives within minutes.</p>
      </div>
    </li>
    <li style="display: grid; grid-template-columns: 20px 1fr; gap: var(--space-inset, 20px)">
      <span aria-hidden="true" style="width: 12px; height: 12px; margin-top: 6px; border-radius: 50%; background: var(--color-accent)"></span>
      <div>
        <h3 style="margin: 0; font: 600 16px var(--font-heading)">Review and publish</h3>
        <p style="margin: var(--space-base, 8px) 0 0; font-size: var(--text-body-size, 15px); line-height: var(--text-body-leading, 1.55); color: var(--color-text-secondary, var(--color-text))">Approve a version and share its link.</p>
      </div>
    </li>
  </ol>
</section>"#,
    },
    Snippet {
        id: "testimonial",
        name: "Testimonial",
        description: "Quote one customer with their name and role.",
        html: r#"<figure style="margin: 0; padding: var(--space-section, 40px) var(--space-inset, 20px); background: var(--color-surface); color: var(--color-on-surface, var(--color-text))">
  <blockquote style="margin: 0; max-width: 60ch; font-family: var(--font-heading); font-size: clamp(20px, 2.5vw, 28px); line-height: 1.3">"It replaced a week of manual work with one review."</blockquote>
  <figcaption style="margin-top: var(--space-inset, 20px); font: 14px var(--font-body); color: var(--color-text-secondary, inherit)">Ana Reyes, head of design at Northwind</figcaption>
</figure>"#,
    },
    Snippet {
        id: "testimonials",
        name: "Testimonial row",
        description: "Three short quotes in a row as social proof.",
        html: r#"<section style="display: grid; grid-template-columns: repeat(auto-fit, minmax(240px, 1fr)); gap: var(--space-inset, 20px); padding: var(--space-section, 40px) var(--space-inset, 20px); background: var(--color-background); color: var(--color-text)">
  <figure style="margin: 0; padding: var(--space-inset, 20px); border-radius: var(--radius-lg, 12px); background: var(--color-surface); color: var(--color-on-surface, var(--color-text))">
    <blockquote style="margin: 0; font-size: var(--text-body-size, 15px); line-height: var(--text-body-leading, 1.55)">"The first draft was already the one we shipped."</blockquote>
    <figcaption style="margin-top: var(--space-base, 8px); font: 13px var(--font-body); color: var(--color-text-secondary, inherit)">Ana Reyes, Northwind</figcaption>
  </figure>
  <figure style="margin: 0; padding: var(--space-inset, 20px); border-radius: var(--radius-lg, 12px); background: var(--color-surface); color: var(--color-on-surface, var(--color-text))">
    <blockquote style="margin: 0; font-size: var(--text-body-size, 15px); line-height: var(--text-body-leading, 1.55)">"Reviewing by link cut our feedback loop in half."</blockquote>
    <figcaption style="margin-top: var(--space-base, 8px); font: 13px var(--font-body); color: var(--color-text-secondary, inherit)">Jonas Weber, Kite</figcaption>
  </figure>
  <figure style="margin: 0; padding: var(--space-inset, 20px); border-radius: var(--radius-lg, 12px); background: var(--color-surface); color: var(--color-on-surface, var(--color-text))">
    <blockquote style="margin: 0; font-size: var(--text-body-size, 15px); line-height: var(--text-body-leading, 1.55)">"One place for the design and the numbers behind it."</blockquote>
    <figcaption style="margin-top: var(--space-base, 8px); font: 13px var(--font-body); color: var(--color-text-secondary, inherit)">Mei Chen, Orbit</figcaption>
  </figure>
</section>"#,
    },
    Snippet {
        id: "faq",
        name: "FAQ",
        description: "Answer the three objections that stop the reader's next step.",
        html: r#"<section style="padding: var(--space-section, 40px) var(--space-inset, 20px); background: var(--color-background); color: var(--color-text)">
  <h2 style="margin: 0 0 var(--space-inset, 20px); font-family: var(--font-heading); font-size: clamp(24px, 3vw, 32px)">Questions</h2>
  <details style="padding: var(--space-inset, 20px) 0; border-bottom: 1px solid var(--color-border, currentColor)" open>
    <summary style="min-height: 44px; cursor: pointer; font: 600 16px var(--font-body)">What does it cost to start?</summary>
    <p style="margin: var(--space-base, 8px) 0 0; font-size: var(--text-body-size, 15px); line-height: var(--text-body-leading, 1.55); color: var(--color-text-secondary, var(--color-text))">The first project is free; a paid plan starts when a second person joins.</p>
  </details>
  <details style="padding: var(--space-inset, 20px) 0; border-bottom: 1px solid var(--color-border, currentColor)">
    <summary style="min-height: 44px; cursor: pointer; font: 600 16px var(--font-body)">Can I bring my own design system?</summary>
    <p style="margin: var(--space-base, 8px) 0 0; font-size: var(--text-body-size, 15px); line-height: var(--text-body-leading, 1.55); color: var(--color-text-secondary, var(--color-text))">Yes: point a bot at its tokens and every artifact follows them.</p>
  </details>
  <details style="padding: var(--space-inset, 20px) 0; border-bottom: 1px solid var(--color-border, currentColor)">
    <summary style="min-height: 44px; cursor: pointer; font: 600 16px var(--font-body)">Where does my work live?</summary>
    <p style="margin: var(--space-base, 8px) 0 0; font-size: var(--text-body-size, 15px); line-height: var(--text-body-leading, 1.55); color: var(--color-text-secondary, var(--color-text))">On this computer, in the workspace and Library you already use.</p>
  </details>
</section>"#,
    },
    Snippet {
        id: "feature-grid",
        name: "Feature grid",
        description: "Explain three capabilities, each a benefit headline and one sentence.",
        html: r#"<section style="padding: var(--space-section, 40px) var(--space-inset, 20px); background: var(--color-background); color: var(--color-text)">
  <div style="display: grid; grid-template-columns: repeat(auto-fit, minmax(240px, 1fr)); gap: var(--space-inset, 20px)">
    <article style="padding: var(--space-inset, 20px); border-radius: var(--radius-lg, 12px); background: var(--color-surface); color: var(--color-on-surface, var(--color-text))">
      <h3 style="margin: 0 0 var(--space-base, 8px); font: 600 17px var(--font-heading)">Starts from your system</h3>
      <p style="margin: 0; font-size: var(--text-body-size, 15px); line-height: var(--text-body-leading, 1.55); color: var(--color-text-secondary, inherit)">Every token, font and shape comes from the design system you picked.</p>
    </article>
    <article style="padding: var(--space-inset, 20px); border-radius: var(--radius-lg, 12px); background: var(--color-surface); color: var(--color-on-surface, var(--color-text))">
      <h3 style="margin: 0 0 var(--space-base, 8px); font: 600 17px var(--font-heading)">Reviewed where it lives</h3>
      <p style="margin: 0; font-size: var(--text-body-size, 15px); line-height: var(--text-body-leading, 1.55); color: var(--color-text-secondary, inherit)">A read-only link lets a guest approve or ask for changes.</p>
    </article>
    <article style="padding: var(--space-inset, 20px); border-radius: var(--radius-lg, 12px); background: var(--color-surface); color: var(--color-on-surface, var(--color-text))">
      <h3 style="margin: 0 0 var(--space-base, 8px); font: 600 17px var(--font-heading)">Handed off cleanly</h3>
      <p style="margin: 0; font-size: var(--text-body-size, 15px); line-height: var(--text-body-leading, 1.55); color: var(--color-text-secondary, inherit)">The approved version becomes code, slides or a diff you can review.</p>
    </article>
  </div>
</section>"#,
    },
    Snippet {
        id: "chart-card",
        name: "Chart card",
        description: "Put one trend and its latest value in a card, with the period named.",
        html: r#"<article style="padding: var(--space-inset, 20px); border-radius: var(--radius-lg, 12px); background: var(--color-surface); color: var(--color-on-surface, var(--color-text))">
  <header style="display: flex; align-items: baseline; justify-content: space-between; gap: var(--space-inset, 20px); margin-bottom: var(--space-inset, 20px)">
    <div>
      <h3 style="margin: 0; font: 600 16px var(--font-heading)">Weekly signups</h3>
      <p style="margin: 2px 0 0; font: 13px var(--font-body); color: var(--color-text-secondary, inherit)">Last 8 weeks</p>
    </div>
    <p style="margin: 0; font: 600 26px/1 var(--font-heading)">1,240</p>
  </header>
  <div role="img" aria-label="Signups rose from 710 to 1,240 over eight weeks" style="display: flex; align-items: end; gap: var(--space-base, 8px); height: 120px">
    <span style="flex: 1; height: 57%; border-radius: var(--radius-sm, 4px); background: var(--color-text-secondary, var(--color-text))"></span>
    <span style="flex: 1; height: 64%; border-radius: var(--radius-sm, 4px); background: var(--color-text-secondary, var(--color-text))"></span>
    <span style="flex: 1; height: 61%; border-radius: var(--radius-sm, 4px); background: var(--color-text-secondary, var(--color-text))"></span>
    <span style="flex: 1; height: 72%; border-radius: var(--radius-sm, 4px); background: var(--color-text-secondary, var(--color-text))"></span>
    <span style="flex: 1; height: 78%; border-radius: var(--radius-sm, 4px); background: var(--color-text-secondary, var(--color-text))"></span>
    <span style="flex: 1; height: 84%; border-radius: var(--radius-sm, 4px); background: var(--color-accent)"></span>
    <span style="flex: 1; height: 92%; border-radius: var(--radius-sm, 4px); background: var(--color-accent)"></span>
    <span style="flex: 1; height: 100%; border-radius: var(--radius-sm, 4px); background: var(--color-accent)"></span>
  </div>
</article>"#,
    },
    Snippet {
        id: "table",
        name: "Data table",
        description: "List exact values across a few columns, with a caption and aligned numbers.",
        html: r#"<section style="padding: var(--space-inset, 20px); background: var(--color-background); color: var(--color-text); overflow-x: auto">
  <table style="width: 100%; border-collapse: collapse; font-size: var(--text-body-size, 15px); line-height: var(--text-body-leading, 1.55)">
    <caption style="text-align: left; margin-bottom: var(--space-base, 8px); font: 600 16px var(--font-heading)">Usage by plan</caption>
    <thead>
      <tr style="text-align: left; color: var(--color-text-secondary, var(--color-text))">
        <th scope="col" style="padding: 8px 12px; border-bottom: 1px solid var(--color-border, currentColor); font-weight: 600">Plan</th>
        <th scope="col" style="padding: 8px 12px; border-bottom: 1px solid var(--color-border, currentColor); font-weight: 600; text-align: right">Accounts</th>
        <th scope="col" style="padding: 8px 12px; border-bottom: 1px solid var(--color-border, currentColor); font-weight: 600; text-align: right">Change</th>
      </tr>
    </thead>
    <tbody>
      <tr>
        <th scope="row" style="padding: 8px 12px; border-bottom: 1px solid var(--color-border, currentColor); font-weight: 400; text-align: left">Starter</th>
        <td style="padding: 8px 12px; border-bottom: 1px solid var(--color-border, currentColor); text-align: right; font-variant-numeric: tabular-nums">1,820</td>
        <td style="padding: 8px 12px; border-bottom: 1px solid var(--color-border, currentColor); text-align: right; font-variant-numeric: tabular-nums">+4%</td>
      </tr>
      <tr>
        <th scope="row" style="padding: 8px 12px; border-bottom: 1px solid var(--color-border, currentColor); font-weight: 400; text-align: left">Team</th>
        <td style="padding: 8px 12px; border-bottom: 1px solid var(--color-border, currentColor); text-align: right; font-variant-numeric: tabular-nums">640</td>
        <td style="padding: 8px 12px; border-bottom: 1px solid var(--color-border, currentColor); text-align: right; font-variant-numeric: tabular-nums">+11%</td>
      </tr>
    </tbody>
  </table>
</section>"#,
    },
    Snippet {
        id: "empty-state",
        name: "Empty state",
        description: "Say what is missing and the one action that fills it.",
        html: r#"<section style="display: grid; justify-items: center; gap: var(--space-inset, 20px); padding: var(--space-section, 40px) var(--space-inset, 20px); text-align: center; background: var(--color-background); color: var(--color-text)">
  <span aria-hidden="true" style="display: grid; place-items: center; width: 56px; height: 56px; border-radius: 50%; background: var(--color-surface); color: var(--color-on-surface, var(--color-text)); font: 24px var(--font-heading)">+</span>
  <div>
    <h2 style="margin: 0; font: 600 20px var(--font-heading)">Nothing here yet</h2>
    <p style="max-width: 44ch; margin: var(--space-base, 8px) auto 0; font-size: var(--text-body-size, 15px); line-height: var(--text-body-leading, 1.55); color: var(--color-text-secondary, var(--color-text))">Create the first one and it will show up here.</p>
  </div>
  <a href="/new" style="display: inline-flex; align-items: center; justify-content: center; min-height: 44px; padding: 10px 18px; border-radius: var(--radius-md, 10px); background: var(--color-accent); color: var(--color-on-accent, var(--color-background)); font: 600 15px var(--font-body); text-decoration: none">Create the first one</a>
</section>"#,
    },
    Snippet {
        id: "form",
        name: "Form",
        description: "Collect a few labelled fields with a visible error and one submit action.",
        html: r#"<form style="display: grid; gap: var(--space-inset, 20px); max-width: 480px; padding: var(--space-inset, 20px); background: var(--color-background); color: var(--color-text)">
  <div style="display: grid; gap: var(--space-base, 8px)">
    <label for="snip-email" style="font: 600 14px var(--font-body)">Email</label>
    <input id="snip-email" name="email" type="email" autocomplete="email" required style="min-height: 44px; padding: 10px 12px; border-radius: var(--radius-md, 10px); border: 1px solid var(--color-border, currentColor); background: var(--color-background); color: var(--color-text); font: 15px var(--font-body)">
    <p id="snip-email-error" style="margin: 0; font: 13px var(--font-body); color: var(--color-danger, var(--color-text-secondary, var(--color-text)))" hidden>Enter an address like name@example.com.</p>
  </div>
  <div style="display: grid; gap: var(--space-base, 8px)">
    <label for="snip-notes" style="font: 600 14px var(--font-body)">What are you making?</label>
    <textarea id="snip-notes" name="notes" rows="3" style="min-height: 44px; padding: 10px 12px; border-radius: var(--radius-md, 10px); border: 1px solid var(--color-border, currentColor); background: var(--color-background); color: var(--color-text); font: 15px var(--font-body)"></textarea>
  </div>
  <button type="submit" style="min-height: 44px; padding: 10px 18px; border: 0; border-radius: var(--radius-md, 10px); background: var(--color-accent); color: var(--color-on-accent, var(--color-background)); font: 600 15px var(--font-body); cursor: pointer">Send</button>
</form>"#,
    },
    Snippet {
        id: "modal",
        name: "Modal dialog",
        description: "Ask for a decision in a panel over the page, with a clear primary action.",
        html: r#"<div role="dialog" aria-modal="true" aria-labelledby="snip-modal-title" style="position: fixed; inset: 0; display: grid; place-items: center; padding: var(--space-inset, 20px); background: color-mix(in srgb, var(--color-text) 40%, transparent)">
  <div style="width: min(100%, 440px); padding: var(--space-inset, 20px); border-radius: var(--radius-lg, 12px); background: var(--color-background); color: var(--color-text)">
    <h2 id="snip-modal-title" style="margin: 0 0 var(--space-base, 8px); font: 600 20px var(--font-heading)">Publish this version?</h2>
    <p style="margin: 0 0 var(--space-inset, 20px); font-size: var(--text-body-size, 15px); line-height: var(--text-body-leading, 1.55); color: var(--color-text-secondary, var(--color-text))">The link you shared will show this version instead.</p>
    <div style="display: flex; flex-wrap: wrap; gap: var(--space-base, 8px); justify-content: end">
      <button type="button" style="min-height: 44px; padding: 10px 18px; border: 0; border-radius: var(--radius-md, 10px); background: var(--color-surface); color: var(--color-on-surface, var(--color-text)); font: 600 15px var(--font-body); cursor: pointer">Cancel</button>
      <button type="button" style="min-height: 44px; padding: 10px 18px; border: 0; border-radius: var(--radius-md, 10px); background: var(--color-accent); color: var(--color-on-accent, var(--color-background)); font: 600 15px var(--font-body); cursor: pointer">Publish</button>
    </div>
  </div>
</div>"#,
    },
    Snippet {
        id: "cta-band",
        name: "Closing action band",
        description: "Repeat the page's action in one full-width band before the footer.",
        html: r#"<section style="display: flex; flex-wrap: wrap; gap: var(--space-inset, 20px); align-items: center; justify-content: space-between; padding: var(--space-section, 40px) var(--space-inset, 20px); background: var(--color-surface); color: var(--color-on-surface, var(--color-text))">
  <div>
    <h2 style="margin: 0; font-family: var(--font-heading); font-size: clamp(22px, 3vw, 30px)">Start with the next artifact</h2>
    <p style="margin: var(--space-base, 8px) 0 0; font-size: var(--text-body-size, 15px); line-height: var(--text-body-leading, 1.55); color: var(--color-text-secondary, inherit)">Same words as the hero, one action.</p>
  </div>
  <a href="/start" style="display: inline-flex; align-items: center; justify-content: center; min-height: 44px; padding: 12px 24px; border-radius: var(--radius-md, 10px); background: var(--color-accent); color: var(--color-on-accent, var(--color-background)); font: 600 15px var(--font-body); text-decoration: none">Start free</a>
</section>"#,
    },
    Snippet {
        id: "login-card",
        name: "Sign-in card",
        description: "Sign in or create an account with one email field and one action.",
        html: r#"<section style="display: grid; place-items: center; min-height: 320px; padding: var(--space-section, 40px) var(--space-inset, 20px); background: var(--color-background); color: var(--color-text)">
  <form style="display: grid; gap: var(--space-inset, 20px); width: min(100%, 360px); padding: var(--space-inset, 20px); border-radius: var(--radius-lg, 12px); background: var(--color-surface); color: var(--color-on-surface, var(--color-text))">
    <h1 style="margin: 0; font: 600 22px var(--font-heading)">Sign in</h1>
    <div style="display: grid; gap: var(--space-base, 8px)">
      <label for="snip-login-email" style="font: 600 14px var(--font-body)">Email</label>
      <input id="snip-login-email" name="email" type="email" autocomplete="email" required style="min-height: 44px; padding: 10px 12px; border-radius: var(--radius-md, 10px); border: 1px solid var(--color-border, currentColor); background: var(--color-background); color: var(--color-text); font: 15px var(--font-body)">
    </div>
    <button type="submit" style="min-height: 44px; padding: 10px 18px; border: 0; border-radius: var(--radius-md, 10px); background: var(--color-accent); color: var(--color-on-accent, var(--color-background)); font: 600 15px var(--font-body); cursor: pointer">Continue</button>
    <p style="margin: 0; font: 13px var(--font-body); color: var(--color-text-secondary, inherit)">No password: a link arrives by email.</p>
  </form>
</section>"#,
    },
    Snippet {
        id: "alert",
        name: "Inline alert",
        description: "Explain a result or a problem in place, with one way forward.",
        html: r#"<div role="status" style="display: flex; flex-wrap: wrap; gap: var(--space-base, 8px) var(--space-inset, 20px); align-items: start; padding: var(--space-inset, 20px); border-radius: var(--radius-md, 10px); background: var(--color-surface); color: var(--color-on-surface, var(--color-text))">
  <strong style="font: 600 15px var(--font-body)">Artifact published</strong>
  <p style="flex: 1 1 240px; margin: 0; font-size: var(--text-body-size, 15px); line-height: var(--text-body-leading, 1.55); color: var(--color-text-secondary, inherit)">The review link works for seven days; send it to whoever needs to approve this.</p>
  <a href="/review" style="display: inline-flex; align-items: center; min-height: 44px; font: 600 14px var(--font-body); color: var(--color-accent)">Open the review</a>
</div>"#,
    },
];

/// `snippets {query?}` → `{snippets}`: the fragments whose id, name, description or HTML contains
/// `query`, in any case, and the whole catalog when it is left out.
pub fn call(method: &str, b: &Value) -> Result<Value> {
    if method != "snippets" {
        bail!("unknown snippet method {method}");
    }
    let query = b["query"].as_str().unwrap_or_default().trim().to_ascii_lowercase();
    let listed: Vec<&Snippet> = SNIPPETS
        .iter()
        .filter(|snippet| {
            query.is_empty()
                || snippet.id.to_ascii_lowercase().contains(&query)
                || snippet.name.to_ascii_lowercase().contains(&query)
                || snippet.description.to_ascii_lowercase().contains(&query)
                || snippet.html.to_ascii_lowercase().contains(&query)
        })
        .collect();
    Ok(json!({"snippets": listed, "query": query, "count": listed.len()}))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn the_catalog_ships_twenty_unique_fragments_that_read_tokens() {
        assert_eq!(SNIPPETS.len(), 20);
        let mut ids = HashSet::new();
        for snippet in SNIPPETS {
            assert!(ids.insert(snippet.id), "duplicate id {}", snippet.id);
            assert!(!snippet.name.trim().is_empty());
            assert!(!snippet.description.trim().is_empty());
            assert!(snippet.html.contains('<'), "{} is not HTML", snippet.id);
            assert!(snippet.html.contains("var(--"), "{} reads no token", snippet.id);
            assert!(!snippet.html.contains('#'), "{} carries a literal color", snippet.id);
        }
        for id in [
            "hero",
            "pricing",
            "kpi-row",
            "timeline",
            "testimonial",
            "faq",
            "footer",
            "chart-card",
            "empty-state",
            "form",
            "nav",
            "modal",
        ] {
            assert!(ids.contains(id), "the {id} snippet ships");
        }
    }

    #[test]
    fn a_search_finds_by_id_name_or_description_and_an_unknown_word_finds_nothing() {
        let hero = call("snippets", &json!({"query": "hero"})).expect("heroes");
        let ids: Vec<&str> =
            hero["snippets"].as_array().expect("a list").iter().filter_map(|s| s["id"].as_str()).collect();
        assert!(ids.contains(&"hero") && ids.contains(&"hero-split"), "{ids:?}");

        let pricing = call("snippets", &json!({"query": "PRICING"})).expect("pricing");
        assert_eq!(pricing["count"], 1);
        assert_eq!(pricing["snippets"][0]["id"], "pricing");

        let empty = call("snippets", &json!({"query": "quarterly-zebra"})).expect("nothing");
        assert_eq!(empty["snippets"], json!([]));
        assert!(call("missing", &json!({})).is_err());
    }
}
