//! The memory benchmark's fixed conversation, distilled the way a bot keeps it: a `MEMORY.md` and topic notes, and
//! the questions a later session asks, each with the notes that answer it. Fixed, so runs compare across time and
//! strategies; synthetic, so no one's real memory is read or written.

pub const MEMORY: &str = "- Prefers short answers with the command first\n- Lives in Porto, works remotely → home.md\n\
- Allergic to peanuts → health/allergies.md\n- Main project is the Lumen billing service → projects/lumen.md\n";

/// `(name, description, body)`.
pub const NOTES: [(&str, &str, &str); 8] = [
    (
        "home.md",
        "Where the user lives and their household",
        "Lives in Porto near the river.\nShares the flat with a partner, Ana, and a cat called Miso.\n",
    ),
    (
        "health/allergies.md",
        "Allergies and food restrictions",
        "Severe peanut allergy; carries an epinephrine pen.\nAvoids shellfish since 2024.\n",
    ),
    (
        "projects/lumen.md",
        "The Lumen billing service the user maintains",
        "Rust service on Postgres.\nDeploys every Tuesday through GitHub Actions.\nOn-call rotation with Bruno.\n",
    ),
    (
        "people/team.md",
        "Colleagues and how to reach them",
        "Bruno: backend lead, prefers Slack.\nCarla: designer, works from Lisbon.\n",
    ),
    (
        "travel/2026-japan.md",
        "The Japan trip planned for spring 2026",
        "Tokyo 3 nights, Kyoto 4 nights.\nFlights booked with TAP through Frankfurt.\n",
    ),
    (
        "hobbies.md",
        "What the user does for fun",
        "Plays the cello on weekends.\nRuns the river trail on Sunday mornings.\n",
    ),
    (
        "finance/budget.md",
        "Monthly budget and savings goals",
        "Saves 20 percent of salary.\nRent is due on the first of the month.\n",
    ),
    (
        "tools/editor.md",
        "Editor and terminal setup",
        "Uses Helix with the gruvbox theme.\nShell is fish with starship.\n",
    ),
];

/// `(question, notes that answer it)`.
pub const QUESTIONS: [(&str, &[&str]); 12] = [
    ("Can I bring peanut snacks to the dinner?", &["health/allergies.md"]),
    ("Who is on call for Lumen with the user?", &["projects/lumen.md", "people/team.md"]),
    ("When does Lumen deploy?", &["projects/lumen.md"]),
    ("What is the cat called?", &["home.md"]),
    ("How long is the Kyoto stay?", &["travel/2026-japan.md"]),
    ("Which airline flies the Japan trip?", &["travel/2026-japan.md"]),
    ("What instrument does the user play?", &["hobbies.md"]),
    ("When is rent due?", &["finance/budget.md"]),
    ("Which editor theme does the user like?", &["tools/editor.md"]),
    ("Where does Carla work from?", &["people/team.md"]),
    ("Does the user eat shellfish?", &["health/allergies.md"]),
    ("Where does the user run on Sundays?", &["hobbies.md"]),
];

/// Words too common to tell notes apart.
pub const STOP_WORDS: [&str; 24] = [
    "the", "user", "does", "what", "when", "where", "which", "who", "with", "for", "and", "can", "how", "long", "is",
    "on", "to", "of", "in", "a", "it", "do", "are", "from",
];
