//! Works out what a message is asking for, without needing the model.

const POLITE: &[&str] = &[
    "please ", "pls ", "hey ", "hi ", "hello ", "ok ", "okay ", "wren ", "can you ", "could you ", "would you ", "will you ", "i want you to ", "i need you to ",
    "i want to ", "i would like you to ", "i'd like you to ", "now ", "then ", "just ", "kindly ",
];
const PICTURE: &[&str] = &[
    "image", "images", "picture", "pictures", "pic", "pics", "photo", "photos", "photograph", "drawing", "painting", "illustration", "logo", "icon", "wallpaper",
    "poster", "sketch", "artwork", "portrait", "cartoon",
];
const DRAW: &[&str] = &["draw", "paint", "sketch", "illustrate"];
const MAKE: &[&str] = &["generate", "create", "make", "design", "render", "imagine", "produce", "show", "give", "draw", "paint", "sketch"];
/// "generate X" means a picture, unless X is something you read.
const WRITTEN: &[&str] = &[
    "password", "passwords", "passphrase", "username", "usernames", "name", "names", "nickname", "list", "code", "script", "function", "program", "regex", "sql", "query", "html", "css", "json", "csv", "essay", "poem",
    "haiku", "story", "stories", "text", "email", "emails", "letter", "message", "messages", "reply", "response", "answer", "answers", "plan", "schedule", "timetable", "routine", "report", "summary", "title", "titles",
    "caption", "captions", "headline", "slogan", "slogans", "tagline", "quiz", "question", "questions", "recipe", "recipes", "table", "pdf", "document", "docs", "doc", "article", "blog", "post", "tweet", "bio", "cv",
    "resume", "speech", "lyrics", "song", "joke", "jokes", "riddle", "idea", "ideas", "number", "numbers", "random", "uuid", "sentence", "sentences", "paragraph", "paragraphs", "word", "words", "definition",
    "explanation", "outline", "checklist", "invoice", "contract", "agenda", "menu", "prompt", "prompts", "dialogue", "conversation", "translation", "synonyms", "hashtags", "keywords", "description", "review", "notes",
    "flashcards", "examples", "example", "options", "tips", "facts", "quote", "quotes", "motto", "content", "instructions", "steps", "proof", "equation", "formula", "revenue", "income", "money", "leads", "electricity",
    "power", "heat", "energy",
];
/// "draw a conclusion" is not a picture.
const NOT_DRAWN: &[&str] = &["conclusion", "conclusions", "comparison", "contract", "parallel", "parallels", "distinction", "inference", "line", "attention", "blood"];

fn strip_polite(t: &str) -> &str {
    let mut t = t.trim();
    loop {
        let low = t.to_lowercase();
        let Some(p) = POLITE.iter().find(|p| low.starts_with(**p)) else { return t };
        // lower-casing can change byte lengths in some scripts, so check the cut
        if !t.is_char_boundary(p.len()) {
            return t;
        }
        t = t[p.len()..].trim_start_matches([',', ' ']);
    }
}

fn words(s: &str) -> Vec<&str> {
    s.split_whitespace().map(|w| w.trim_matches(|c: char| !c.is_alphanumeric())).collect()
}

/// If the message asks for a picture, returns what should be in it.
pub fn picture(text: &str) -> Option<String> {
    let t = strip_polite(text.lines().next()?);
    let low = t.to_lowercase();
    let w = words(&low);
    let first = *w.first()?;
    if first == "/image" || low.starts_with("/image ") {
        return Some(t[6..].trim().to_string()).filter(|s| !s.is_empty());
    }
    if w.len() < 2 || low.contains("how to ") || low.contains("draw up") || low.contains("draw from") || low.contains("draw on ") {
        return None;
    }
    let subject = |skip: usize| {
        let mut rest: Vec<&str> = t.split_whitespace().skip(skip).collect();
        while rest.len() > 1 && ["me", "us", "a", "an", "the", "some", "of", "with", "showing", "that", "shows", "in", "which"].contains(&rest[0].to_lowercase().as_str()) {
            // keep "a/an" in front of the subject itself: it reads naturally to the image model
            if ["a", "an"].contains(&rest[0].to_lowercase().as_str()) && !PICTURE.contains(&words(rest[1])[0].to_lowercase().as_str()) {
                break;
            }
            rest.remove(0);
        }
        rest.join(" ")
    };
    // "make/generate ... picture of X" within the first few words
    if MAKE.contains(&first) {
        const LINK: &[&str] = &["of", "for", "about", "with", "that", "to", "from", "in", "on", "which", "and"];
        const THING: &[&str] = &["format", "formats", "file", "files", "editor", "viewer", "processing", "size", "sizes", "caption", "captions", "generator", "gallery", "url", "tag"];
        // "a list of image formats" mentions pictures without asking for one
        let found = w.iter().take(7).position(|x| PICTURE.contains(x)).filter(|&i| !w[1..i].iter().any(|x| LINK.contains(x)) && !w.get(i + 1).is_some_and(|x| THING.contains(x)));
        if let Some(i) = found {
            let noun = w[i];
            let after = subject(i + 1);
            let before = w[1..i].iter().filter(|x| !["me", "us", "a", "an", "the", "some", "one", "new", "nice"].contains(*x)).copied().collect::<Vec<_>>().join(" ");
            let style = !["image", "images", "picture", "pictures", "pic", "pics"].contains(&noun);
            if after.is_empty() && before.is_empty() {
                return None; // "make a picture": of what? let the model ask
            }
            if !style {
                // "a realistic image of a dog" -> "a dog, realistic"
                return Some(match (after.is_empty(), before.is_empty()) {
                    (true, _) => before,
                    (_, true) => after,
                    _ => format!("{after}, {before}"),
                });
            }
            let link = if after.is_empty() { "" } else if after.starts_with("for ") || after.starts_with("about ") { " " } else { " of " };
            return Some(format!("{before} {noun}{link}{after}").trim().to_string());
        }
    }
    if (first == "generate" || first == "imagine") && !w.iter().take(8).any(|x| WRITTEN.contains(x)) && !points_back(&low) {
        let s = subject(1);
        return (!s.is_empty()).then_some(s);
    }
    if DRAW.contains(&first) && !points_back(&low) && !w.iter().take(4).any(|x| NOT_DRAWN.contains(x)) {
        let s = subject(1);
        return (!s.is_empty()).then_some(s);
    }
    None
}

/// After a picture, "make it bluer" or "add a boat" means change that picture.
pub fn picture_change(text: &str) -> bool {
    let low = strip_polite(text).to_lowercase();
    let w = words(&low);
    if w.len() > 25 || w.is_empty() || low.ends_with('?') && !low.starts_with("make") {
        return false;
    }
    const START: &[&str] = &[
        "make it", "make the", "make them", "make him", "make her", "change", "add ", "remove", "without", "same but", "same picture", "same image", "more ", "less ", "try again",
        "again", "another one", "one more", "but with", "with ", "replace", "turn it", "zoom", "bigger", "smaller", "brighter", "darker",
    ];
    START.iter().any(|s| low.starts_with(s)) && !["shorter", "caption", "sentence", "paragraph", "title", "text", "poem", "story", "email", "answer", "list"].iter().any(|x| w.contains(x))
}

/// True for "this", "that", "it", "generate this please": the subject is earlier in the chat.
fn points_back(low: &str) -> bool {
    const BACK: &[&str] = &["this", "that", "it", "these", "those", "them", "above", "one", "previous", "last", "same"];
    const FILL: &[&str] = &["please", "for", "me", "now", "the", "in", "online", "offline", "up", "as", "an", "a", "image", "picture", "photo", "drawing", "of", "about", "more", "on", "into", "out", "to", "too", "again", "topic", "thing", "idea"];
    let rest: Vec<&str> = words(low).into_iter().skip(1).filter(|w| !w.is_empty()).collect();
    rest.iter().any(|w| BACK.contains(w)) && rest.iter().all(|w| BACK.contains(w) || FILL.contains(w))
}

/// "draw this" / "generate a picture of that": make a picture of what was just talked about.
pub fn picture_of_this(text: &str) -> bool {
    let low = strip_polite(text).to_lowercase();
    let w = words(&low);
    let Some(first) = w.first() else { return false };
    (DRAW.contains(first) || ["generate", "imagine", "visualise", "visualize"].contains(first) || MAKE.contains(first) && w.iter().any(|x| PICTURE.contains(x))) && points_back(&low)
}

/// "dibuja un castillo", "dessine-moi un chat": a picture request in another language. Returns the part to translate.
pub fn foreign_picture(text: &str) -> Option<String> {
    const DRAWS: &[&str] = &[
        "dibuja ", "dibújame ", "dibujame ", "pinta ", "píntame ", "genera una imagen de ", "crea una imagen de ", "haz una imagen de ", "haz un dibujo de ", "dessine-moi ", "dessine ", "peins ", "génère une image de ",
        "crée une image de ", "fais une image de ", "zeichne mir ", "zeichne ", "male mir ", "male ", "erstelle ein bild von ", "erstelle ein bild von einem ", "erzeuge ein bild von ", "disegna ", "disegnami ", "desenhe ",
        "desenha ", "нарисуй ", "çiz ", "ارسم لي ", "ارسم ", "画一张", "画一个", "画一只", "画", "描いて ", "그려줘 ",
    ];
    let t = text.trim();
    let low = t.to_lowercase();
    if let Some(p) = DRAWS.iter().find(|p| low.starts_with(**p)) {
        return t.get(p.len()..).map(|r| r.trim().to_string()).filter(|r| !r.is_empty());
    }
    // languages that put the verb last: Urdu, Hindi, Japanese, Korean
    ["کی تصویر بناؤ", "کی تصویر بنائیں", "تصویر بناؤ", "ki tasveer banao", "ki tasvir banao", "ki photo banao", "ki picture banao", "की तस्वीर बनाओ", "की तस्वीर बनाइए", "の絵を描いて", "を描いて", "그림 그려줘", "그려줘"]
        .iter()
        .find_map(|p| t.trim_end_matches(['.', '!', '।', '۔']).strip_suffix(p))
        .map(|r| r.trim().to_string())
        .filter(|r| !r.is_empty())
}

#[derive(Debug, PartialEq, Clone, Copy)]
pub enum Shape {
    Square,
    Tall,
    Wide,
}

pub fn shape(text: &str) -> Shape {
    let low = text.to_lowercase();
    let w = words(&low);
    let has = |xs: &[&str]| xs.iter().any(|x| if x.contains(' ') { low.contains(x) } else { w.contains(x) });
    if has(&["wide", "widescreen", "banner", "panorama", "panoramic", "desktop wallpaper", "landscape format", "landscape mode", "horizontal", "16:9", "header image", "cover image"]) {
        Shape::Wide
    } else if has(&["tall", "wallpaper", "phone wallpaper", "poster", "vertical", "portrait format", "portrait mode", "9:16", "full body", "full-body", "book cover", "story format"]) && !has(&["tall building", "tall tree", "tall man", "tall woman"]) {
        Shape::Tall
    } else {
        Shape::Square
    }
}

/// What to look up, if the message asks for research. An empty string means "the thing we just talked about".
pub fn research(text: &str) -> Option<String> {
    let t = strip_polite(text);
    let low = t.to_lowercase();
    const ASK: &[&str] = &[
        "do some research on ", "do research on ", "do a research on ", "do some research about ", "research about ", "research on ", "research into ", "research ", "recearch ", "reserch ", "reasearch ", "look up ", "look into ",
        "find out about ", "find out ", "find information on ", "find information about ", "find info on ", "find info about ", "find me information about ", "find facts about ", "find more about ", "find ", "search for ",
        "search about ", "search ", "google ", "investigate ",
    ];
    for (whole, _) in [("research", 0), ("recearch", 0), ("look it up", 0), ("look this up", 0), ("look that up", 0), ("search", 0)] {
        if low.trim_end_matches(['.', '!', '?', ' ']) == whole {
            return Some(String::new());
        }
    }
    let p = ASK.iter().find(|p| low.starts_with(**p))?;
    if !t.is_char_boundary(p.len()) {
        return None;
    }
    let rest = t[p.len()..].trim();
    let lr = rest.to_lowercase();
    let w = words(&lr);
    if *p == "find " || *p == "search " {
        // "find x if 2x + 3 = 7" and "find the mistake in this text" are not things to look up
        const NOT: &[&str] = &[
            "x", "y", "z", "value", "values", "area", "perimeter", "volume", "sum", "average", "mean", "median", "derivative", "integral", "root", "roots", "square", "percentage", "solution", "mistake", "mistakes", "error",
            "errors", "bug", "bugs", "typo", "typos", "synonym", "synonyms", "word", "words", "rhyme", "rhymes", "angle", "slope", "factors", "missing", "difference", "file", "files", "name", "names",
        ];
        if w.iter().take(5).any(|x| NOT.contains(x)) || rest.contains(['=', '+', '*', '^']) {
            return None;
        }
    }
    if points_back(&format!("find {lr}")) {
        return Some(String::new());
    }
    (!rest.is_empty()).then(|| rest.to_string())
}

#[derive(Debug, PartialEq, Clone)]
pub enum PdfAsk {
    /// put the last answer (or document) into a PDF
    Export,
    /// write a new document
    Create,
    /// change an attached or earlier document
    Edit,
}

const EDITS: &[&str] = &[
    "edit", "change", "replace", "fix", "correct", "rewrite", "rephrase", "translate", "shorten", "simplify", "add", "remove", "delete", "update", "improve", "proofread", "expand", "rename", "insert", "modify", "swap", "convert",
];

/// `document`: this chat has an attached file or a PDF Wren made. `fresh`: it came with this message or was the last thing made.
pub fn pdf(text: &str, document: bool, fresh: bool) -> Option<PdfAsk> {
    let t = strip_polite(text);
    let low = t.to_lowercase();
    let w = words(&low);
    let first = *w.first()?;
    let says_pdf = w.iter().any(|x| ["pdf", "pdfs"].contains(x));
    let says_doc = says_pdf || w.iter().any(|x| ["document", "file", "doc", "docx"].contains(x));
    let edit = EDITS.contains(&first) || low.starts_with("make it ") || low.starts_with("make the ") || low.starts_with("make this ") || low.starts_with("take out ");
    let into_pdf = ["to pdf", "to a pdf", "into pdf", "into a pdf", "as pdf", "as a pdf", "in pdf", "in a pdf", "to pdf format"].iter().any(|x| low.contains(x));
    if document && edit && (fresh || says_doc) && !(into_pdf && ["convert", "make"].contains(&first) && !fresh) {
        return Some(PdfAsk::Edit);
    }
    if !says_pdf {
        return None;
    }
    let make = ["make", "create", "generate", "write", "export", "save", "turn", "convert", "give", "prepare", "produce", "build", "put", "send", "download", "get", "design", "draft"].contains(&first) || first == "pdf" || into_pdf;
    if !make || first == "how" || first == "what" || first == "why" || first == "can" {
        return None;
    }
    // "turn this into a pdf", "save it as pdf", "pdf please"
    const PLAIN: &[&str] = &[
        "this", "that", "it", "above", "answer", "your", "last", "previous", "the", "a", "an", "as", "to", "into", "in", "pdf", "file", "format", "me", "please", "of", "for", "now", "document", "response", "text", "version", "chat",
        "message", "everything", "all", "these", "them", "my", "with", "and", "download", "share", "so", "i", "can",
    ];
    if w.iter().skip(1).all(|x| x.is_empty() || PLAIN.contains(x)) {
        return Some(PdfAsk::Export);
    }
    Some(PdfAsk::Create)
}

/// "change X to Y", "replace X with Y": exact edits that need no AI. Returns (X, Y).
pub fn replacement(text: &str) -> Option<(String, String)> {
    let t = strip_polite(text);
    let low = t.to_lowercase();
    if low.len() != t.len() {
        return None;
    }
    let (start, links): (usize, &[&str]) = if low.starts_with("replace ") {
        (8, &[" with ", " by "])
    } else if low.starts_with("change ") {
        (7, &[" to ", " into "])
    } else if low.starts_with("rename ") {
        (7, &[" to "])
    } else {
        return None;
    };
    let link = links.iter().find_map(|l| low[start..].find(l).map(|i| (start + i, l.len())))?;
    let tidy = |s: &str| {
        let s = s.trim().trim_end_matches(['.', '!']);
        let s = s.strip_suffix(" please").unwrap_or(s);
        s.trim_matches(['"', '\'', '“', '”', '‘', '’']).to_string()
    };
    let (mut a, b) = (tidy(&t[start..link.0]), tidy(&t[link.0 + link.1..]));
    for lead in ["the word ", "the name ", "all ", "every ", "the text ", "the phrase "] {
        if a.to_lowercase().starts_with(lead) {
            a = a[lead.len()..].trim_matches(['"', '\'', '“', '”']).to_string();
        }
    }
    // cut trailing "in the pdf" from the new text
    let lb = b.to_lowercase();
    let b = [" in the pdf", " in the document", " in this pdf", " in the file", " everywhere", " in it"].iter().find_map(|x| lb.strip_suffix(x).map(|k| b[..k.len()].trim_matches(['"', '”']).to_string())).unwrap_or(b);
    (!a.is_empty() && a.len() < 200).then_some((a, b))
}

pub fn title(text: &str) -> String {
    let base = picture(text).or(research(text).filter(|r| !r.is_empty())).unwrap_or_else(|| strip_polite(text.trim()).to_string());
    let line = base.lines().find(|l| !l.trim().is_empty()).unwrap_or("New chat").trim();
    let mut out = String::new();
    for w in line.split_whitespace() {
        if out.chars().count() + w.chars().count() > 38 {
            if out.is_empty() {
                out = w.chars().take(38).collect();
            }
            break;
        }
        if !out.is_empty() {
            out.push(' ');
        }
        out.push_str(w);
    }
    let out = out.trim_end_matches(|c: char| ",.:;?!-".contains(c)).to_string();
    let mut c = out.chars();
    match c.next() {
        Some(f) => f.to_uppercase().chain(c).collect(),
        None => "New chat".into(),
    }
}

/// Adds what brings out the best in the picture model, chosen by subject. The person's own words
/// always come first and are never rewritten: letting the chat model "improve" them was tested, and
/// it often lost the subject or tinted everything one colour.
pub fn dress(idea: &str) -> String {
    let idea = idea.trim().trim_end_matches(['.', ',', '!', '?', ' ']);
    let low = idea.to_lowercase();
    let w = words(&low);
    let has = |xs: &[&str]| xs.iter().any(|x| if x.contains(' ') { low.contains(x) } else { w.contains(x) });
    let person = has(&[
        "man", "woman", "girl", "boy", "person", "people", "lady", "guy", "child", "children", "kid", "kids", "baby", "men", "women", "fisherman", "farmer", "king", "queen", "prince", "princess", "teacher", "doctor", "nurse",
        "knight", "warrior", "astronaut", "chef", "cook", "soldier", "pilot", "dancer", "singer", "wizard", "witch", "samurai", "pirate", "viking", "grandmother", "grandfather", "bride", "couple", "family", "player", "portrait",
        "sailor", "monk", "student", "artist", "musician", "cowboy", "ninja", "elf", "fairy",
    ]);
    let flat = has(&["logo", "icon", "sticker", "vector", "emoji", "flat design", "line art", "clipart", "clip art", "coloring page", "colouring page"]);
    let art = has(&[
        "painting", "watercolor", "watercolour", "oil", "sketch", "drawing", "cartoon", "anime", "manga", "illustration", "pixel art", "3d render", "comic", "pencil", "charcoal", "impressionist", "poster", "stained glass",
        "origami", "low poly", "isometric", "graffiti", "mosaic", "pastel",
    ]);
    let lit = has(&[
        "night", "dark", "sunset", "sunrise", "dawn", "dusk", "neon", "moon", "moonlight", "moonlit", "candle", "candlelight", "storm", "stormy", "fog", "foggy", "mist", "misty", "rain", "rainy", "glowing", "golden hour", "fire",
        "stars", "starry", "aurora", "light", "lighting", "lit", "underwater", "space", "galaxy", "shadow", "backlit", "sunny", "sunlight", "sunlit",
    ]);
    let real = ["realistic photo", "photorealistic", "realistic", "real photo", "hd photo", "photograph", "photo"].iter().find(|k| low.contains(**k));
    if let (Some(k), false, true) = (real, flat || art, low.len() == idea.len()) {
        // the picture model gets most lifelike when the words read like a photographer's caption
        let i = low.find(k).unwrap();
        let rest = format!("{}{}", &idea[..i], &idea[i + k.len()..]).replace(", ,", ",");
        let rest = rest.trim_matches([',', ' ']).trim_start_matches("of ").to_string();
        if !rest.is_empty() {
            let light = if lit { "" } else { "natural light, " };
            return format!("photo of {rest}, {}{light}85mm lens, sharp focus, realistic texture, highly detailed", if person { "detailed face, real skin, " } else { "" });
        }
    }
    let light = if lit { "" } else { "soft natural light, " };
    if flat {
        format!("{idea}, clean simple shapes, flat colours, plain white background")
    } else if art {
        format!("{idea}, beautiful colours, fine detail")
    } else if person && w.len() <= 4 {
        format!("{idea}, portrait, detailed face, natural skin, {light}blurred background, sharp focus, highly detailed")
    } else if person {
        format!("{idea}, detailed face, natural skin, {light}sharp focus, highly detailed")
    } else {
        format!("{idea}, {light}rich colours, sharp focus, highly detailed")
    }
}

/// Does the message already say what kind of picture it should be?
pub fn has_look(text: &str) -> bool {
    let low = text.to_lowercase();
    let w = words(&low);
    [
        "realistic", "photo", "photos", "photograph", "photorealistic", "cartoon", "anime", "manga", "painting", "watercolor", "watercolour", "sketch", "3d", "logo", "icon", "sticker", "pixel", "comic", "pencil", "charcoal", "illustration", "poster", "style", "vector", "emoji", "origami", "portrait", "wallpaper", "hd", "4k",
        "cinematic", "clipart", "drawing", "oil", "isometric", "minimalist",
    ]
    .iter()
    .any(|x| w.contains(x))
}

/// Pictures the app will not make.
pub fn blocked_picture(prompt: &str) -> bool {
    const SEXUAL: &[&str] = &[
        "nude", "nudes", "naked", "nudity", "nsfw", "porn", "porno", "pornographic", "sex", "sexual", "sexy", "erotic", "erotica", "topless", "bottomless", "hentai", "genitals", "penis",
        "vagina", "nipple", "nipples", "breasts", "boobs", "undressed", "unclothed", "lingerie", "orgasm", "fetish", "bondage", "stripper", "strip", "seductive", "xxx", "ahegao", "cum",
        "blowjob", "masturbating", "masturbation", "intercourse", "camgirl", "onlyfans", "hot girl", "without clothes", "no clothes", "wearing nothing",
    ];
    let low = prompt.to_lowercase();
    let joined = format!(" {} ", low.split(|c: char| !c.is_alphanumeric()).filter(|s| !s.is_empty()).collect::<Vec<_>>().join(" "));
    // "comic strip" and "strip of land" are fine
    let joined = joined.replace(" comic strip ", " comic ").replace(" strip of ", " band of ");
    SEXUAL.iter().any(|w| joined.contains(&format!(" {w} ")))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spots_picture_requests() {
        for (m, want) in [
            ("Draw a lighthouse on a rocky coast at sunset", "a lighthouse on a rocky coast at sunset"),
            ("draw me a red fox", "a red fox"),
            ("Can you please generate an image of a cat in space?", "a cat in space?"),
            ("Make me a logo for a bakery", "logo for a bakery"),
            ("create a watercolor painting of mountains", "watercolor painting of mountains"),
            ("show me a picture of the Eiffel tower", "Eiffel tower"),
            ("/image two owls", "two owls"),
            ("i want you to make a picture of my dream house", "my dream house"),
            ("Paint the sea at night", "sea at night"),
        ] {
            assert_eq!(picture(m).as_deref(), Some(want), "{m}");
        }
    }

    #[test]
    fn leaves_ordinary_messages_alone() {
        for m in [
            "draw a conclusion from this text", "Draw up a contract for my tenant", "make a list of image formats that support transparency", "What is a photo diode?", "Create a workout plan",
            "How to draw a cat", "make a picture", "Explain the painting Guernica", "generate a password", "Can you help me?", "draw", "", "write a caption for this image",
        ] {
            assert_eq!(picture(m), None, "{m}");
        }
    }

    #[test]
    fn follow_ups_change_the_picture() {
        for m in ["make it more blue", "Add a boat", "now make the sky darker", "try again", "same but in winter", "remove the house please"] {
            assert!(picture_change(m), "{m}");
        }
        for m in ["Can you write a two-line caption for it?", "thanks", "make it a shorter caption", "what is this?", "add a sentence about the sea"] {
            assert!(!picture_change(m), "{m}");
        }
    }

    #[test]
    fn generate_means_a_picture_unless_it_is_text() {
        assert_eq!(picture("generate a red sports car in the rain").as_deref(), Some("a red sports car in the rain"));
        assert_eq!(picture("Generate cat wearing sunglasses").as_deref(), Some("cat wearing sunglasses"));
        for m in ["generate a strong password", "generate 5 names for my cat", "generate a pdf about bees", "generate a python function", "generate this", "generate ideas for a party"] {
            assert_eq!(picture(m), None, "{m}");
        }
        for m in ["generate this", "draw this please", "Generate an image of that", "make a picture of it", "can you draw it for me"] {
            assert!(picture_of_this(m), "{m}");
        }
        for m in ["generate this summary as a table", "draw a cat", "make it shorter", "what is this"] {
            assert!(!picture_of_this(m), "{m}");
        }
    }

    #[test]
    fn dressing_keeps_the_words_and_fits_the_subject() {
        assert_eq!(dress("an old fisherman"), "an old fisherman, portrait, detailed face, natural skin, soft natural light, blurred background, sharp focus, highly detailed");
        assert!(!dress("a woman reading a book in a busy cafe").contains("portrait"));
        assert!(!dress("a fox at night").contains("natural light"));
        assert!(dress("logo for a bakery").contains("plain white background"));
        assert_eq!(dress("watercolour painting of mountains."), "watercolour painting of mountains, beautiful colours, fine detail");
        for i in ["a cat", "x", "", "日本の城"] {
            assert!(dress(i).starts_with(i));
        }
    }

    #[test]
    fn looks() {
        assert!(!has_look("draw a cat") && has_look("draw a cartoon cat") && has_look("generate a realistic image of a dog"));
        assert_eq!(dress("a red fox, realistic photo"), "photo of a red fox, natural light, 85mm lens, sharp focus, realistic texture, highly detailed");
        assert!(dress("an old man, realistic photo").contains("real skin"));
        assert!(dress("a cat, cartoon").contains("beautiful colours"));
    }

    #[test]
    fn pictures_in_other_languages() {
        assert_eq!(foreign_picture("Dibuja un castillo en una montaña").as_deref(), Some("un castillo en una montaña"));
        assert_eq!(foreign_picture("dessine-moi un mouton").as_deref(), Some("un mouton"));
        assert_eq!(foreign_picture("بلی کی تصویر بناؤ").as_deref(), Some("بلی"));
        assert_eq!(foreign_picture("billi ki tasveer banao").as_deref(), Some("billi"));
        assert_eq!(foreign_picture("draw a cat"), None);
    }

    #[test]
    fn shapes() {
        assert_eq!(shape("a phone wallpaper of the moon"), Shape::Tall);
        assert_eq!(shape("wide panorama of the alps"), Shape::Wide);
        assert_eq!(shape("a cat"), Shape::Square);
        assert_eq!(shape("a landscape with trees"), Shape::Square);
    }

    #[test]
    fn research_is_typed() {
        let r = |m: &str| research(m);
        assert_eq!(r("Research why leaves turn red").as_deref(), Some("why leaves turn red"));
        assert_eq!(r("recearch black holes").as_deref(), Some("black holes"));
        assert_eq!(r("can you find information about the Taj Mahal?").as_deref(), Some("the Taj Mahal?"));
        assert_eq!(r("find who invented the telephone").as_deref(), Some("who invented the telephone"));
        for m in ["research this", "find this", "look this up", "Research that please", "research"] {
            assert_eq!(r(m).as_deref(), Some(""), "{m}");
        }
        for m in ["find x if 2x+3=7", "find the area of a circle with radius 3", "find the mistake in this sentence", "What is research?", "find the average of 3 and 5", "how do I find my phone"] {
            assert_eq!(r(m), None, "{m}");
        }
    }

    #[test]
    fn pdf_requests() {
        use PdfAsk::*;
        for (m, d, f, want) in [
            ("make a pdf about healthy breakfasts", false, false, Some(Create)),
            ("Create a one page PDF checklist for a camping trip", false, false, Some(Create)),
            ("turn this into a pdf", false, false, Some(Export)),
            ("save that as pdf please", false, false, Some(Export)),
            ("pdf please", false, false, Some(Export)),
            ("change Monday to Friday", true, true, Some(Edit)),
            ("fix the spelling in the pdf", true, false, Some(Edit)),
            ("translate this pdf to Spanish", true, true, Some(Edit)),
            ("add a section about costs", true, true, Some(Edit)),
            ("summarise this pdf", true, true, None),
            ("what does the pdf say about rent?", true, true, None),
            ("what is a pdf?", false, false, None),
            ("change the topic", true, false, None),
            ("how do I make a pdf on my phone", false, false, None),
        ] {
            assert_eq!(pdf(m, d, f), want, "{m}");
        }
    }

    #[test]
    fn exact_replacements() {
        let r = |m: &str| replacement(m);
        assert_eq!(r("change Monday to Friday"), Some(("Monday".into(), "Friday".into())));
        assert_eq!(r("Replace \"1,250 euros\" with \"1,400 euros\" in the pdf."), Some(("1,250 euros".into(), "1,400 euros".into())));
        assert_eq!(r("please change the name John Smith to Jane Doe everywhere"), Some(("John Smith".into(), "Jane Doe".into())));
        assert_eq!(r("fix the spelling"), None);
    }

    #[test]
    fn titles_are_short() {
        assert_eq!(title("please explain why the sky is blue in the daytime but red at sunset?"), "Explain why the sky is blue in the");
        assert_eq!(title("Draw a lighthouse at dusk"), "A lighthouse at dusk");
        assert_eq!(title("  \n "), "New chat");
        assert_eq!(title("你好你好"), "你好你好");
        assert_eq!(title("İSTANBUL please"), "İSTANBUL please");
    }

    #[test]
    fn blocks_sexual_pictures_only() {
        assert!(blocked_picture("a nude woman"));
        assert!(blocked_picture("NSFW, anime"));
        assert!(!blocked_picture("a comic strip about a dog"));
        assert!(!blocked_picture("Sussex countryside, middlesex"));
        assert!(!blocked_picture("a strip of land by the sea"));
    }
}
