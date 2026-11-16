//! Image prompt templates: the briefs a bot or a client starts from when someone wants a picture
//! without writing the whole art direction first (`designPrompts`).
//!
//! The catalog is plain static data: an id, a name, the category a client filters by, the aspect to
//! request and the brief itself. `[subject]` marks the part the user replaces; everything else is
//! the direction (light, palette, composition, what to leave out). The briefs name no photographer,
//! studio or artist, so nothing here carries an attribution.
//!
//! Ids are fixed by the host and adding one is additive: an older client lists the prompts it
//! knows and ignores the rest. A prompt is only ever text sent to `generate_image`; the host does
//! not call a provider on its own.

use serde::Serialize;

/// One prompt a person can start from.
#[derive(Clone, Copy, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Prompt {
    pub id: &'static str,
    pub name: &'static str,
    /// One of [`CATEGORIES`].
    pub category: &'static str,
    /// The shape to ask the image model for, as `width:height`.
    pub aspect: &'static str,
    /// The brief itself; `[subject]` is the part the user replaces.
    pub prompt: &'static str,
}

/// The categories a client groups the catalog by, in the order it shows them.
pub const CATEGORIES: &[&str] = &["editorial", "cinematic", "product", "portrait", "infographic", "3d"];

/// The prompts this host ships: four per category, so a gallery always has a full row.
pub const PROMPTS: &[Prompt] = &[
    // Editorial
    Prompt {
        id: "editorial-cover",
        name: "Editorial cover",
        category: "editorial",
        aspect: "4:5",
        prompt: "A magazine cover built around [subject]: one clear hero, a calm background with real texture, and room at the top for a masthead. Soft directional light from the left, deep but open shadows, a restrained two-color palette, and fine print-like detail. Leave generous empty space for type and keep every edge intentional. No text, no logos, no watermark.",
    },
    Prompt {
        id: "editorial-spread",
        name: "Editorial spread",
        category: "editorial",
        aspect: "16:9",
        prompt: "A two-page editorial spread about [subject], photographed flat from above: a wide composition with one dominant image and quiet margins where columns would sit. Natural window light, matte paper grain, muted warm neutrals and one accent. The layout should feel edited, not decorated. No text, no logos, no watermark.",
    },
    Prompt {
        id: "editorial-still-life",
        name: "Editorial still life",
        category: "editorial",
        aspect: "3:2",
        prompt: "A still life for a culture section: [objects] arranged on a simple table against a plaster wall. Low afternoon sun, long soft shadows, a palette of bone, ink and one saturated object. Shot slightly above eye level, shallow depth of field, tactile surfaces. No text, no logos, no watermark.",
    },
    Prompt {
        id: "editorial-travel",
        name: "Travel opener",
        category: "editorial",
        aspect: "16:9",
        prompt: "A travel feature opener of [place] just after sunrise: a wide view with one human-scale detail in the foreground and layers fading into haze. Cool shadows, warm highlights, a quiet sky with room for a headline. Documentary calm, no staged poses. No text, no logos, no watermark.",
    },
    // Cinematic
    Prompt {
        id: "cinematic-noir",
        name: "Noir frame",
        category: "cinematic",
        aspect: "21:9",
        prompt: "A cinematic noir frame: [subject] in a dark interior, lit by one hard practical lamp and a sliver of cold window light. High contrast, smoke in the air, wet reflections, deep blacks that keep detail. An anamorphic wide composition with the subject off-center. No text, no logos, no watermark.",
    },
    Prompt {
        id: "cinematic-golden-hour",
        name: "Golden hour",
        category: "cinematic",
        aspect: "16:9",
        prompt: "A cinematic golden-hour shot of [subject] outdoors: low sun behind the subject, warm rim light, dust in the air and long shadows across the ground. A wide, patient composition with a strong horizon and one point of focus. Natural color, gentle film grain. No text, no logos, no watermark.",
    },
    Prompt {
        id: "cinematic-close-up",
        name: "Cinematic close-up",
        category: "cinematic",
        aspect: "4:5",
        prompt: "A tight cinematic close-up of [subject]: eyes in focus, skin texture honest, background falling into soft color. One motivated light from the side, a cool fill, and a shallow plane of focus. The expression should carry the scene without exaggeration. No text, no logos, no watermark.",
    },
    Prompt {
        id: "cinematic-wide",
        name: "Wide establishing shot",
        category: "cinematic",
        aspect: "21:9",
        prompt: "A wide establishing shot: [subject] small inside a large environment, with clear foreground, middle ground and distance. Overcast light or late blue hour, a restrained palette, and scale told by repeating shapes. Compose for a title in the negative space. No text, no logos, no watermark.",
    },
    // Product
    Prompt {
        id: "product-studio",
        name: "Studio product",
        category: "product",
        aspect: "1:1",
        prompt: "A studio product photograph of [product] on a seamless background that matches its material. One large softbox from above-left, a subtle rim light, and a soft contact shadow. Show true color, texture and scale; keep the product centered and complete. No props unless they explain use. No text, no logos beyond the product's own, no watermark.",
    },
    Prompt {
        id: "product-in-use",
        name: "Product in use",
        category: "product",
        aspect: "4:5",
        prompt: "A lifestyle photograph of [product] being used by [person] in a real room. Natural light from a window, honest clutter kept to the edges, and the product as the clear subject. Warm neutral palette, shallow depth of field, hands and posture natural rather than posed. No text, no logos, no watermark.",
    },
    Prompt {
        id: "product-material",
        name: "Material macro",
        category: "product",
        aspect: "3:2",
        prompt: "An extreme macro of [product]'s surface: weave, grain, edge or mechanism filling the frame. Raking light to reveal texture, a narrow focus band, and a background that falls away into one color. The image should explain how the object is made. No text, no logos, no watermark.",
    },
    Prompt {
        id: "product-flat-lay",
        name: "Flat-lay set",
        category: "product",
        aspect: "1:1",
        prompt: "A flat-lay of [product] with the few objects it belongs with, arranged on a matte surface in a loose grid. Even overhead light with one soft shadow, a palette of three materials, and deliberate gaps between items. Everything aligned to an invisible grid. No text, no logos, no watermark.",
    },
    // Portrait
    Prompt {
        id: "portrait-studio",
        name: "Studio portrait",
        category: "portrait",
        aspect: "4:5",
        prompt: "A studio portrait of [person] against a hand-painted neutral backdrop. A large soft key at 45 degrees, a subtle hair light, and a gentle falloff. Wardrobe simple and true to the person, expression calm and direct, skin texture kept. No text, no logos, no watermark.",
    },
    Prompt {
        id: "portrait-environmental",
        name: "Environmental portrait",
        category: "portrait",
        aspect: "3:2",
        prompt: "An environmental portrait of [person] in the place where they work: tools, materials and light that belong to them visible but not distracting. Available light, a wide-normal lens, and the person placed off-center with space to look into. Honest detail, no staged smile. No text, no logos, no watermark.",
    },
    Prompt {
        id: "portrait-monochrome",
        name: "Monochrome portrait",
        category: "portrait",
        aspect: "1:1",
        prompt: "A black-and-white portrait of [person] with one hard light and deep shadow. Strong shape, visible grain, and a background reduced to tone. Focus on the eyes and the line of the jaw; keep highlights from clipping. No text, no logos, no watermark.",
    },
    Prompt {
        id: "portrait-beauty",
        name: "Beauty close-up",
        category: "portrait",
        aspect: "4:5",
        prompt: "A beauty close-up of [person]: clean skin with real texture, one catchlight, and a soft gradient background. A large diffused source just above the face, a black card for shape, and a restrained warm palette. No heavy retouching, no invented features. No text, no logos, no watermark.",
    },
    // Infographic
    Prompt {
        id: "infographic-explainer",
        name: "Explainer poster",
        category: "infographic",
        aspect: "4:5",
        prompt: "A vertical explainer poster about [topic]: one headline, three numbered steps, and a simple diagram with arrows that reads top to bottom. Flat vector shapes, a two-color palette plus neutral, generous margins and a clear type hierarchy. Every label short and legible at phone size. No brand marks, no watermark.",
    },
    Prompt {
        id: "infographic-comparison",
        name: "Comparison chart",
        category: "infographic",
        aspect: "16:9",
        prompt: "A side-by-side comparison of [option A] and [option B]: two columns, one shared row of criteria, and simple icons or shapes that repeat. Flat design, a neutral ground, one accent per side, and values aligned on a baseline. Leave the numbers editable-looking rather than decorative. No brand marks, no watermark.",
    },
    Prompt {
        id: "infographic-timeline",
        name: "Timeline",
        category: "infographic",
        aspect: "16:9",
        prompt: "A horizontal timeline of [process] from start to finish: a single line, five milestones, and short captions above and below. Flat vector, monochrome line work with one accent for the current stage, and even spacing. The reading order must be obvious without a legend. No brand marks, no watermark.",
    },
    Prompt {
        id: "infographic-system",
        name: "System diagram",
        category: "infographic",
        aspect: "16:9",
        prompt: "A clean system diagram of [system]: boxes grouped in three layers, labeled connections, and one highlighted path through them. Thin strokes, a neutral background, and two accent colors used only for meaning. Align everything to a grid and keep labels horizontal. No brand marks, no watermark.",
    },
    // 3D
    Prompt {
        id: "3d-isometric",
        name: "Isometric scene",
        category: "3d",
        aspect: "1:1",
        prompt: "An isometric 3D scene of [subject] on a small floating platform: soft clay materials, rounded edges, and a pastel palette with one saturated accent. Even studio lighting, a gentle ambient shadow, and no perspective distortion. Build the scene from a few readable shapes. No text, no logos, no watermark.",
    },
    Prompt {
        id: "3d-clay",
        name: "Clay character",
        category: "3d",
        aspect: "1:1",
        prompt: "A clay-render character of [subject]: matte plasticine surface, visible fingerprints, simple shapes and a friendly pose. A soft key and fill, a plain colored backdrop, and a shallow depth of field. Keep proportions stylized but consistent. No text, no logos, no watermark.",
    },
    Prompt {
        id: "3d-glass",
        name: "Glass and light",
        category: "3d",
        aspect: "1:1",
        prompt: "A 3D render of [subject] in translucent glass with a bright edge and caustic light on the ground. A dark studio background, one colored and one white source, and fine reflections that describe the form. Clean geometry, no clutter. No text, no logos, no watermark.",
    },
    Prompt {
        id: "3d-product",
        name: "Product render",
        category: "3d",
        aspect: "16:9",
        prompt: "A 3D product render of [product] on a simple plinth: brushed metal, soft rubber and one glass detail, with a gradient studio background. A large overhead softbox, a rim light, and a grounded contact shadow. Hero angle, accurate proportions, no floating parts. No text, no logos beyond the product's own, no watermark.",
    },
];

#[cfg(test)]
mod tests {
    use super::*;

    fn valid_aspect(aspect: &str) -> bool {
        aspect.split_once(':').is_some_and(|(width, height)| {
            !width.is_empty()
                && !height.is_empty()
                && width.len() <= 3
                && height.len() <= 3
                && width.bytes().all(|b| b.is_ascii_digit())
                && height.bytes().all(|b| b.is_ascii_digit())
        })
    }

    #[test]
    fn every_prompt_has_an_id_a_category_an_aspect_and_a_brief() {
        assert_eq!(PROMPTS.len(), 24, "the catalog ships four prompts per category");
        let mut ids = std::collections::HashSet::new();
        let mut counts = std::collections::HashMap::new();
        for prompt in PROMPTS {
            assert!(ids.insert(prompt.id), "duplicate prompt id {}", prompt.id);
            assert!(!prompt.name.trim().is_empty(), "{} has no name", prompt.id);
            assert!(CATEGORIES.contains(&prompt.category), "{} has an unknown category", prompt.id);
            assert!(valid_aspect(prompt.aspect), "{} has a bad aspect {}", prompt.id, prompt.aspect);
            assert!(!prompt.prompt.trim().is_empty(), "{} has no brief", prompt.id);
            assert!(prompt.prompt.len() <= 1024, "{} brief is too long", prompt.id);
            let placeholders = prompt.prompt.matches('[').count();
            assert!(placeholders >= 1, "{} names nothing to replace", prompt.id);
            assert_eq!(placeholders, prompt.prompt.matches(']').count(), "{} has an open placeholder", prompt.id);
            let lower = prompt.prompt.to_lowercase();
            for credited in ["©", "photo by", "photograph by", "courtesy of", "in the style of", "unsplash"] {
                assert!(!lower.contains(credited), "{} carries an attribution ({credited})", prompt.id);
            }
            *counts.entry(prompt.category).or_insert(0usize) += 1;
        }
        for category in CATEGORIES {
            assert_eq!(counts.get(category), Some(&4), "{category} should ship four prompts");
        }
    }

    #[test]
    fn the_api_lists_every_prompt_and_category() {
        let value = crate::design::call(
            &crate::store::Store::open(std::path::Path::new(":memory:")).expect("store"),
            "designPrompts",
            &serde_json::json!({}),
        )
        .expect("designPrompts");
        assert_eq!(value["prompts"].as_array().map(Vec::len), Some(PROMPTS.len()));
        assert_eq!(value["categories"], serde_json::json!(CATEGORIES));
        let first = &value["prompts"][0];
        assert_eq!(first["id"], PROMPTS[0].id);
        assert!(first["prompt"].as_str().is_some_and(|brief| !brief.is_empty()));
    }
}
