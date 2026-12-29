//! Hinglish: Hindi in English letters, mixed with English. Understanding it, writing it, saying it.
//! People never see Devanagari; it is only used inside, because the voice reads Hindi best that way.
use std::{collections::{HashMap, HashSet}, io::Read, sync::OnceLock};

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub enum Lang {
    #[default]
    English,
    Hinglish,
}
impl Lang {
    pub fn of(s: &str) -> Lang {
        match s { "english" => Lang::English, _ => Lang::Hinglish }
    }
    pub fn is_hi(self) -> bool {
        self != Lang::English
    }
}

// ---------- the word list ----------

struct Dict {
    deva: HashMap<String, String>,
    sound: HashMap<String, String>,
    english: HashSet<String>,
    roman: HashMap<String, String>,
}
/// Spellings that sound the same get the same key: "aasaan", "asan" and "aasan".
fn key(w: &str) -> String {
    let mut s = w.to_string();
    for (a, b) in [("chh", "C"), ("ch", "C"), ("sh", "s"), ("ph", "f"), ("aa", "a"), ("ee", "i"), ("oo", "u"), ("ei", "e"), ("ai", "e"), ("ay", "e"), ("au", "o"), ("ou", "o"), ("w", "v"), ("q", "k"), ("z", "j"), ("y", "i")] {
        s = s.replace(a, b);
    }
    let mut o = String::new();
    for c in s.chars() {
        if o.chars().last() != Some(c) {
            o.push(c);
        }
    }
    o
}
fn dict() -> &'static Dict {
    static D: OnceLock<Dict> = OnceLock::new();
    D.get_or_init(|| {
        let mut t = String::new();
        let _ = flate2::read::GzDecoder::new(&include_bytes!("../assets/hindi.txt.gz")[..]).read_to_string(&mut t);
        let mut part = t.split("\n#\n");
        let (a, b, loans) = (part.next().unwrap_or(""), part.next().unwrap_or(""), part.next().unwrap_or(""));
        let mut d = Dict { deva: HashMap::new(), sound: HashMap::new(), english: b.lines().map(Into::into).collect(), roman: HashMap::new() };
        for (r, h) in a.lines().filter_map(|l| l.split_once(' ')) {
            d.deva.insert(r.into(), h.into());
            d.sound.entry(key(r)).or_insert_with(|| h.into());
            let h = bare(h);
            // the everyday spelling is the one the lessons use, else the shortest
            let mine = lesson_words().contains(r);
            match d.roman.get(&h) {
                Some(x) if lesson_words().contains(x.as_str()) || !mine && x.len() <= r.len() => {}
                _ => { d.roman.insert(h, r.into()); }
            }
        }
        for (r, h) in include_str!("../assets/say-hi.txt").lines().filter_map(|l| l.split_once(' ')) {
            d.deva.insert(r.into(), h.into());
        }
        // वीडियो goes back to "video"
        for (r, h) in loans.lines().filter_map(|l| l.split_once(' ')) {
            let old = d.roman.get(&bare(h)).is_some_and(|x| lesson_words().contains(x.as_str()));
            if !old || lesson_words().contains(r) {
                d.roman.insert(bare(h), r.into());
            }
        }
        d
    })
}
fn lesson_words() -> &'static HashSet<String> {
    static W: OnceLock<HashSet<String>> = OnceLock::new();
    W.get_or_init(|| include_str!("../assets/hinglish.txt").to_lowercase().split(|c: char| !c.is_ascii_alphabetic()).filter(|w| w.len() > 1).map(Into::into).collect())
}
/// Without the dots people leave out when typing: ज़ and ज.
fn bare(h: &str) -> String {
    h.chars().filter_map(|c| match c {
        '\u{93c}' | '\u{200c}' | '\u{200d}' => None,
        'ँ' => Some('ं'),
        '\u{958}' => Some('क'), '\u{959}' => Some('ख'), '\u{95a}' => Some('ग'), '\u{95b}' => Some('ज'), '\u{95c}' => Some('ड'), '\u{95d}' => Some('ढ'), '\u{95e}' => Some('फ'),
        c => Some(c),
    }).collect()
}
fn is_deva(c: char) -> bool {
    ('\u{900}'..='\u{97f}').contains(&c)
}

/// Hinglish to Devanagari. English words stay as they are, the way Indians write them.
pub fn deva(s: &str) -> String {
    let d = dict();
    let c: Vec<char> = s.chars().collect();
    let (mut o, mut i) = (String::new(), 0);
    while i < c.len() {
        if !c[i].is_ascii_alphabetic() {
            o.push(c[i]);
            i += 1;
            continue;
        }
        let a = i;
        while i < c.len() && (c[i].is_ascii_alphabetic() || c[i] == '\'' && c.get(i + 1).is_some_and(char::is_ascii_alphabetic)) {
            i += 1;
        }
        let w: String = c[a..i].iter().collect();
        let low = w.to_lowercase();
        // "UP", "DNA", "x²", "H₂O" and "sin x" are not Hindi
        let code = w.len() > 1 && w.chars().all(|c| c.is_ascii_uppercase()) || c.get(i).is_some_and(|c| c.is_ascii_digit() || "²³₂₃₆⁺=^".contains(*c)) || a > 0 && (c[a - 1].is_ascii_digit() || "=√".contains(c[a - 1]));
        if code || w.len() < 2 {
            o += &w;
            continue;
        }
        if low == "use" {
            // "use karo" is English, "use rokta hai" is Hindi
            let next: String = c[i..].iter().skip_while(|c| **c == ' ').take_while(|c| c.is_alphabetic()).collect::<String>().to_lowercase();
            o += if ["kar", "ho", "hot", "ki"].iter().any(|k| next.starts_with(k)) || next.is_empty() || next == "ne" { &w } else { "उसे" };
            continue;
        }
        o += match d.deva.get(&low) {
            Some(h) => h,
            None if d.english.contains(&low) || low.len() < 3 => &w,
            None => d.sound.get(&key(&low)).unwrap_or(&w),
        };
    }
    // full stops become the Hindi one after Hindi words
    let c: Vec<char> = o.chars().collect();
    (0..c.len()).map(|i| if c[i] == '.' && i > 0 && is_deva(c[i - 1]) && c.get(i + 1).is_none_or(|n| n.is_whitespace() || *n == '*') { '।' } else { c[i] }).collect()
}

/// Devanagari typed by the person, in Roman letters.
pub fn roman(s: &str) -> String {
    let mut o = String::new();
    let mut w = String::new();
    for c in s.chars().chain([' ']) {
        if is_deva(c) && c != '।' && c != '॥' {
            w.push(c);
            continue;
        }
        if !w.is_empty() {
            // the unit and the law, not the holy word: it stands in physics far more often here
            o += &matches!(w.as_str(), "ओम" | "ओह्म").then(|| "Ohm".to_string()).or_else(|| dict().roman.get(&bare(&w)).cloned()).unwrap_or_else(|| spell(&w));
            w.clear();
        }
        o.push(if c == '।' { '.' } else { c });
    }
    o.trim_end().into()
}
/// The app shows English letters only, whatever the model writes.
pub fn latin(s: &str) -> String {
    if !s.chars().any(is_deva) {
        return s.into();
    }
    let end = &s[s.trim_end().len()..];
    roman(s) + end
}
/// Letter by letter, for words that are not in the list.
fn spell(w: &str) -> String {
    const K: &str = "कk खkh गg घgh चch छchh जj झjh टt ठth डd ढdh णn तt थth दd धdh नn पp फf बb भbh मm यy रr लl वv शsh षsh सs हh ङn ञn ळl";
    const M: &str = "ाa िi ीi ुu ूu ेe ैai ोo ौau ृri ॉo ॅe";
    const V: &str = "अa आaa इi ईee उu ऊoo एe ऐai ओo औau ऋri ऑo";
    let get = |t: &str, c: char| t.split(' ').find_map(|x| x.strip_prefix(c)).map(str::to_string);
    let c: Vec<char> = bare(w).chars().collect();
    let mut o = String::new();
    for i in 0..c.len() {
        if let Some(k) = get(K, c[i]) {
            o += &k;
            if c.get(i + 1).is_some_and(|n| get(K, *n).is_some() || get(V, *n).is_some() || *n == 'ं') {
                o.push('a');
            }
        } else if let Some(m) = get(M, c[i]).or(get(V, c[i])) {
            o += &m;
        } else if c[i] == 'ं' {
            o.push('n');
        }
    }
    o
}

// ---------- is it Hindi? ----------

const MARKS: &[&str] = &["hai", "hain", "ka", "ki", "ke", "ko", "kya", "kyu", "kyun", "kyon", "kyo", "kaise", "kese", "kaisa", "kaun", "kon", "kab", "kahan", "kitna", "kitne", "kitni", "mein", "mai", "se", "par", "pe", "hota", "hoti", "hote", "karo", "kar", "karna", "karte", "karein", "karu", "karun", "batao", "btao", "bataiye", "bata", "samjhao", "samjha", "samjhaiye", "sikhao", "banao", "banado", "bana", "banaye", "banaiye", "banate", "nahi", "nahin", "mujhe", "mera", "mere", "meri", "aur", "tum", "aap", "tu", "ek", "yeh", "ye", "woh", "wo", "tha", "thi", "chahiye", "likho", "dikhao", "sunao", "padhao", "matlab", "liye", "toh", "bhi", "nikalo", "bhai", "yaar", "hoga", "raha", "rahi", "hu", "hoon", "ho", "baare", "bare", "namaste", "shukriya", "dhanyavad", "accha", "acha", "achha", "theek", "thik", "haan", "karke", "kyunki"];

pub fn has_deva(s: &str) -> bool {
    s.chars().filter(|c| is_deva(*c)).count() * 3 > s.chars().filter(|c| c.is_alphabetic()).count()
}
/// Hindi in Roman letters. One mark is enough in a short message, longer ones need two.
pub fn is_hinglish(s: &str) -> bool {
    let low = s.to_lowercase();
    let w: Vec<&str> = low.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).collect();
    // "fractions par quiz lo": no other Hindi word gives it away
    const THINGS: &[&str] = &["quiz", "test", "mcq", "video", "notes", "ppt", "presentation", "slides", "pdf"];
    if w.windows(2).any(|p| ["par", "pe", "ka", "ki", "ke"].contains(&p[0]) && THINGS.contains(&p[1]) || p[1] == "lo" && THINGS.contains(&p[0])) {
        return true;
    }
    const SHARED: &[&str] = &["par", "ho", "hu", "ye", "wo", "bare", "mai", "tu", "bana", "se", "pe", "kar", "ka", "ki", "ek", "mere", "aur", "ko"];
    let hits = w.iter().filter(|x| MARKS.contains(x)).count();
    let sure = w.iter().filter(|x| MARKS.contains(x) && !SHARED.contains(x)).count();
    sure >= 1 && hits * 9 >= w.len() || hits >= 2 && hits * 6 >= w.len()
}

// ---------- understanding requests ----------

const FILL: &[&str] = &["par", "pe", "ka", "ki", "ke", "ko", "kaa", "ek", "mujhe", "mujhko", "mere", "mera", "liye", "please", "pls", "plz", "baare", "bare", "mein", "me", "mai", "main", "samjhao", "samjha", "samjhaiye", "samjhaye", "samjhana", "samjhaao", "batao", "btao", "bataiye", "bataye", "bata", "batana", "sikhao", "sikha", "padhao", "kya", "hai", "hain", "h", "hota", "hoti", "hote", "banao", "banado", "bana", "banaye", "banaiye", "banana", "do", "de", "dijiye", "dena", "dikhao", "dikha", "chahiye", "chaiye", "karo", "kar", "kijiye", "karna", "sunao", "aur", "bhai", "yaar", "wren", "hey", "hi", "hello", "ok", "acha", "accha", "achha", "zara", "jara", "thoda", "wala", "wali", "wale", "ache", "achhe", "achi", "achhi", "se", "bolo", "the", "a", "an", "video", "explainer", "explain", "notes", "note", "likho", "likh", "hue", "handwritten", "haath", "ppt", "presentation", "slides", "slide", "quiz", "test", "lo", "le", "sawaal", "sawal", "poocho", "pucho", "puchho", "mcq", "photo", "tasveer", "tasvir", "picture", "image", "pic", "chitra", "drawing", "pdf", "make", "create", "generate", "matlab", "aap", "tum", "mujhse", "about", "on", "of", "liya", "ab", "research", "search", "dhundho", "dhoondo", "dhundo", "chhota", "chota", "sa", "naya", "nayi", "fir", "phir"];

fn trim_fill(w: &[&str]) -> String {
    let (mut a, mut b) = (0, w.len());
    while a < b && FILL.contains(&w[a]) {
        a += 1;
    }
    while b > a && FILL.contains(&w[b - 1]) {
        b -= 1;
    }
    let t = w[a..b].join(" ");
    // "is topic", "iska", "isko": what we just talked about
    if ["is", "iska", "iski", "iske", "isko", "ispe", "ispar", "isi", "is topic", "yeh", "ye", "uska", "is", "same", "isse", "is topic par"].contains(&t.as_str()) { String::new() } else { t }
}

/// An English question with the order behind it: "A car … Find the retardation. video banao".
/// The question is kept exactly as typed.
fn order_last(text: &str) -> Option<String> {
    let t = text.trim().trim_end_matches(['.', '!', '?', ' ']);
    let mut w: Vec<&str> = t.split_whitespace().collect();
    let low = |s: &str| s.to_lowercase();
    if !["banao", "banado", "bana", "banaye", "banaiye", "chahiye", "dikhao", "do", "karo"].contains(&low(w.last()?).as_str()) {
        return None;
    }
    while w.last().is_some_and(|x| ["banao", "banado", "bana", "banaye", "banaiye", "chahiye", "dikhao", "do", "karo"].contains(&low(x).as_str())) {
        w.pop();
    }
    let head = match low(w.pop()?).as_str() { "video" | "vedio" | "vidio" => "make a video about ", "notes" => "make handwritten notes about ", _ => return None };
    while w.last().is_some_and(|x| ["ka", "ki", "ke", "par", "pe", "ek", "iska", "isko", "is", "please", "pls", "mujhe"].contains(&low(x).as_str())) {
        w.pop();
    }
    let q = w.join(" ");
    let q = q.trim_end_matches([' ', ',', '-']);
    (w.len() > 3 && !is_hinglish(q)).then(|| format!("{head}{q}"))
}
/// What a Hinglish or Hindi message asks for, in the English order the rest of the app understands.
/// None when the message is not Hindi.
pub fn english(text: &str) -> Option<String> {
    let hi = has_deva(text);
    if let Some(t) = (!hi).then(|| order_last(text)).flatten() {
        return Some(t);
    }
    if !hi && !is_hinglish(text) || text.len() > 1500 {
        return None;
    }
    let text = if hi { roman(text) } else { text.to_string() };
    // the commas of a sum keep its parts apart: "x >= 0, y >= 0"
    let sum = text.contains(['=', '<', '>', '≤', '≥', '∫']);
    let low = text.to_lowercase().replace(['?', '!', '"', '“', '”', '।'], " ").replace(',', if sum { ", " } else { " " });
    let low = low.trim_end_matches(['.', ' ']).to_string();
    let mut s = format!(" {} ", low.split_whitespace().collect::<Vec<_>>().join(" "));
    // how to say it
    let mut tail = "";
    for (k, t) in [(" caveman ki tarah ", " like a caveman"), (" caveman style mein ", " like a caveman"), (" caveman style me ", " like a caveman"), (" caveman style ", " like a caveman"), (" caveman jaise ", " like a caveman"), (" caveman ", " like a caveman"),
        (" chhote bachhe ki tarah ", " for kids"), (" chote bache ki tarah ", " for kids"), (" chhote bachhe ko ", " for kids"), (" chhote bachhon ke liye ", " for kids"), (" chote bacho ke liye ", " for kids"), (" chote bachon ke liye ", " for kids"), (" bachhon ke liye ", " for kids"), (" bacho ke liye ", " for kids"), (" bachon ke liye ", " for kids"), (" bachhe ki tarah ", " for kids"), (" bache ki tarah ", " for kids"), (" pehli class ", " for kids"), (" bilkul aasaan ", " for kids"),
        (" aasaan bhasha mein ", ""), (" aasan bhasha mein ", ""), (" asan bhasha me ", ""), (" aasan bhasha me ", ""), (" simple bhasha mein ", ""), (" simple language mein ", ""), (" hinglish mein ", ""), (" hinglish me ", ""), (" hindi mein ", ""), (" hindi me ", ""), (" english mein ", ""), (" english me ", ""), (" roman hindi mein ", "")] {
        if s.contains(k) {
            s = s.replace(k, " ");
            if tail.is_empty() {
                tail = t;
            }
        }
    }
    if let Some(m) = maths(s.trim()) {
        return Some(m);
    }
    let w: Vec<&str> = s.split_whitespace().collect();
    let has = |k: &[&str]| w.iter().any(|x| k.contains(x));
    let make = has(&["banao", "banado", "bana", "banaye", "banaiye", "do", "de", "dijiye", "chahiye", "chaiye", "dikhao", "dikha", "karo", "make", "create", "banana", "likho", "samjhao", "batao", "likh"]);
    let about = |head: &str| {
        let t = trim_fill(&w);
        Some(format!("{head}{}{tail}", if t.is_empty() { "this".into() } else { t }))
    };
    if has(&["video", "vedio", "vidio"]) && make && !has(&["call", "game", "editing"]) {
        return about("make a video about ");
    }
    if has(&["ppt", "presentation", "slides", "powerpoint"]) && (make || w.len() < 5) {
        return about("make a presentation about ");
    }
    if has(&["pdf"]) && make {
        return about("make a pdf about ");
    }
    if has(&["notes"]) && (make || w.len() < 5) {
        return about("make handwritten notes about ");
    }
    if has(&["quiz", "mcq", "mcqs"]) || s.contains(" test lo ") || s.contains(" sawaal poocho ") || s.contains(" sawal pucho ") || s.contains(" sawaal pucho ") || s.contains(" test le ") {
        return about("quiz me on ");
    }
    if has(&["photo", "tasveer", "tasvir", "picture", "image", "pic", "chitra", "drawing"]) && has(&["banao", "banado", "bana", "banaye", "banaiye", "generate", "create", "make", "chahiye", "dikhao"]) {
        return Some(format!("draw {}", scene(&trim_fill(&w))));
    }
    if has(&["research", "dhundho", "dhoondo", "dhundo"]) || s.contains(" search karo ") {
        return about("research ");
    }
    let asks = has(&["samjhao", "samjha", "samjhaiye", "samjhaye", "batao", "btao", "bataiye", "bata", "kya", "kaise", "kese", "kyun", "kyu", "kyon", "kaun", "kon", "kab", "kahan", "sikhao", "padhao", "matlab"]);
    if asks || !tail.is_empty() {
        // the question itself stays in Hindi: the lessons know those words
        return Some(format!("{}{tail}", trim_ask(&w)));
    }
    Some(format!("{}{tail}", s.trim()))
}
/// "diabetes kyun hota hai" -> "what is diabetes": what to look up in the encyclopedia.
pub fn subject(q: &str) -> String {
    const ASK: &[&str] = &["kaise", "kese", "kyun", "kyu", "kyon", "kaun", "kon", "kab", "kahan", "kitna", "kitne", "kitni", "kisne", "banta", "banti", "hua", "hui", "tha", "thi", "karta", "karti", "karte", "wala", "liye", "farak", "difference", "bahut", "nahi", "karein", "karna", "chalta", "chalti", "aata", "aati", "kiya", "gaya", "bheja", "lagta", "lagti"];
    let low = q.to_lowercase().replace(|c: char| !c.is_alphanumeric() && c != '-', " ");
    let w: Vec<&str> = low.split_whitespace().filter(|w| !FILL.contains(w) && !ASK.contains(w)).collect();
    if w.is_empty() || w.len() > 4 { String::new() } else { format!("what is {}", w.join(" ")) }
}
/// Keeps "kaise" and "kyun", drops "mujhe … samjhao".
fn trim_ask(w: &[&str]) -> String {
    let t = trim_fill(w);
    if t.is_empty() { w.join(" ") } else { t }
}

/// A few hundred everyday words, enough to tell the picture maker what to draw.
fn scene(t: &str) -> String {
    const W: &str = "sher=lion baagh=tiger bagh=tiger haathi=elephant hathi=elephant billi=cat kutta=dog kutte=dog gaay=cow gai=cow bhains=buffalo ghoda=horse bandar=monkey bhalu=bear khargosh=rabbit lomdi=fox hiran=deer mor=peacock tota=parrot chidiya=bird kabootar=pigeon ullu=owl murgi=hen machhli=fish machli=fish saanp=snake kachhua=turtle mendhak=frog titli=butterfly makdi=spider oont=camel bakri=goat bhed=sheep suar=pig chuha=mouse magarmachh=crocodile \
        ladka=boy ladki=girl aadmi=man aurat=woman bachha=child bacha=child bachhe=children bache=children budha=old-man kisan=farmer raja=king rani=queen sainik=soldier doctor=doctor dost=friends parivaar=family pari=fairy bhoot=ghost rakshas=monster \
        ghar=house gaon=village sheher=city shehar=city mandir=temple masjid=mosque gurudwara=gurdwara qila=fort kila=fort mahal=palace pul=bridge sadak=road bazaar=market school=school khet=farm-field kuan=well jhopdi=hut \
        pahad=mountains pahado=mountains pahadon=mountains nadi=river samundar=sea samandar=sea jheel=lake jungle=jungle jangal=jungle registan=desert baraf=snow barf=snow aasman=sky asman=sky suraj=sun chaand=moon chand=moon taare=stars tare=stars badal=clouds baadal=clouds baarish=rain barish=rain toofan=storm indradhanush=rainbow dhoop=sunshine raat=night subah=morning shaam=evening sham=evening aag=fire paani=water pani=water hawa=wind zameen=ground \
        ped=tree phool=flower phul=flower patta=leaf ghaas=grass bagicha=garden baag=garden gulab=rose kamal=lotus suryamukhi=sunflower aam=mango seb=apple kela=banana tarbooj=watermelon khana=food roti=roti chai=tea doodh=milk mithai=sweets \
        gaadi=car gadi=car rail=train railgaadi=train naav=boat nav=boat jahaz=ship hawai-jahaz=aeroplane auto=auto-rickshaw cycle=bicycle patang=kite kitaab=book kitab=book kursi=chair mez=table diya=oil-lamp deepak=oil-lamp \
        laal=red lal=red neela=blue nila=blue hara=green peela=yellow pila=yellow kaala=black kala=black safed=white gulabi=pink narangi=orange bada=big badi=big chhota=small chota=small chhoti=small sundar=beautiful pyaara=cute pyara=cute pyaari=cute purana=old naya=new khush=happy udaas=sad gussa=angry udta=flying udti=flying daudta=running daudti=running baitha=sitting baithi=sitting khelta=playing khelte=playing sota=sleeping soti=sleeping naachta=dancing naachte=dancing khaata=eating khata=eating khaate=eating padhta=reading padhti=reading hasta=smiling \
        ek=a do=two teen=three char=four mein=in me=in par=on pe=on ke=* ka=* ki=* hua=* hui=* hue=* aur=and saath=with sath=with upar=above neeche=under niche=under paas=near pas=near andar=inside bahar=outside kinare=beside wala=* wali=* wale=* hai=* hain=* jo=* raha=* rahi=* rahe=* ko=* se=*";
    static S: OnceLock<HashMap<&'static str, &'static str>> = OnceLock::new();
    let m = S.get_or_init(|| W.split_whitespace().filter_map(|p| p.split_once('=')).collect());
    let w: Vec<String> = t.split_whitespace().filter_map(|x| match m.get(x) { Some(&"*") => None, Some(e) => Some(e.replace('-', " ")), None => Some(x.into()) }).collect();
    // "jungle in lion" -> "lion in jungle"
    if let Some(i) = w.iter().position(|x| ["in", "on", "above", "under", "near", "inside", "outside", "beside"].contains(&x.as_str())) {
        if i > 0 && i + 1 < w.len() {
            return format!("{} {} {}", w[i + 1..].join(" "), w[i], w[..i].join(" "));
        }
    }
    w.join(" ")
}
/// Did the little dictionary know every word?
pub fn scene_known(t: &str) -> bool {
    !is_hinglish(t) && t.split_whitespace().all(|w| dict().english.contains(w) || !dict().deva.contains_key(w))
}

/// "80 ka 25% kitna hota hai" -> "25% of 80".
fn maths(s: &str) -> Option<String> {
    let t = s.trim();
    let num = |x: &str| !x.is_empty() && x.trim_start_matches('₹').replace(',', "").parse::<f64>().is_ok();
    let clean = |x: &str| x.trim_start_matches('₹').replace(',', "");
    let digits = t.chars().any(|c| c.is_ascii_digit());
    let letters = t.contains('=') || t.contains('^') || t.contains('²');
    if !digits && !letters && !t.contains("sin") && !t.contains("cos") && !t.contains("x") {
        return None;
    }
    let w: Vec<&str> = t.split_whitespace().collect();
    let has = |k: &[&str]| w.iter().any(|x| k.contains(x));
    let of = |i: usize| ["ka", "ki", "ke"].contains(w.get(i).unwrap_or(&""));
    // 80 ka 25% / 80 ka 25 percent / 25% of
    for i in 0..w.len().saturating_sub(2) {
        if num(w[i]) && of(i + 1) {
            let p = w[i + 2].trim_end_matches('%');
            if num(p) && (w[i + 2].ends_with('%') || ["percent", "pratishat", "fisadi", "%"].contains(w.get(i + 3).unwrap_or(&""))) {
                return Some(format!("{p}% of {}", clean(w[i])));
            }
        }
    }
    // the thing before "ka/ki/ke" and the wanted thing after it
    let strip = |x: &str| -> String {
        let v: Vec<&str> = x.split_whitespace().filter(|y| !["agar", "toh", "to", "ek", "mujhe", "please", "hai", "hain", "batao", "nikalo", "karo", "karein", "karen", "kijiye", "do", "solve", "hal", "kya", "kitna", "kitni", "hoga", "hogi", "find", "calculate", "ko", "is", "equation", "wale", "wali", "wala", "value", "ki", "ka", "ke", "bhai", "nikaalo", "nikalna", "nikaalna", "kaise", "kare"].contains(y)).collect();
        v.join(" ")
    };
    const WANT: &[(&[&str], &str)] = &[
        (&["square root", "vargmool", "varg mool", "under root"], "square root of "), (&["cube root", "ghanmool"], "cube root of "),
        (&["lcm", "ltsp"], "LCM of "), (&["hcf", "gcd"], "HCF of "), (&["derivative", "differentiation", "differentiate", "avkalan"], "differentiate "),
        (&["integration", "integral", "integrate", "samakalan"], "integrate "), (&["average", "ausat", "mean"], "average of "), (&["median"], "median of "), (&["mode"], "mode of "),
        (&["prime factors", "prime factorisation", "prime factorization"], "prime factors of "), (&["factorise", "factorize", "factor", "gunankhand"], "factorise "), (&["simplify", "simplified"], "simplify "), (&["factorial"], "factorial of "),
    ];
    for (names, out) in WANT {
        if let Some(n) = names.iter().find(|n| format!(" {t} ").contains(&format!(" {n} "))) {
            let rest = strip(&format!(" {t} ").replace(&format!(" {n} "), " "));
            let rest = rest.replace(" aur ", " and ").replace(" or ", " and ");
            return (!rest.is_empty()).then(|| format!("{out}{rest}"));
        }
    }
    // areas
    for (shape, say) in [("circle", "circle"), ("vritt", "circle"), ("square", "square"), ("varg", "square"), ("rectangle", "rectangle"), ("aayat", "rectangle"), ("triangle", "triangle"), ("tribhuj", "triangle"), ("sphere", "sphere"), ("cube", "cube"), ("cylinder", "cylinder"), ("cone", "cone")] {
        if w.contains(&shape) {
            let what = if has(&["area", "kshetrafal", "chhetrafal"]) { "area" } else if has(&["perimeter", "parimap"]) { "perimeter" } else if has(&["circumference", "paridhi"]) { "circumference" } else if has(&["volume", "aayatan"]) { "volume" } else { break };
            let sizes: Vec<String> = w.iter().enumerate().filter_map(|(i, x)| match *x {
                "radius" | "diameter" | "base" | "height" | "length" | "width" | "side" | "breadth" => w.iter().skip(i + 1).take(3).find(|y| num(y)).map(|n| format!("{x} {n}")),
                "trijya" | "vyas" | "aadhar" | "unchai" | "lambai" | "chaudai" | "bhuja" => w.iter().skip(i + 1).take(3).find(|y| num(y)).map(|n| format!("{} {n}", match *x { "trijya" => "radius", "vyas" => "diameter", "aadhar" => "base", "unchai" => "height", "lambai" => "length", "chaudai" => "width", _ => "side" })),
                _ => None,
            }).collect();
            if !sizes.is_empty() {
                return Some(format!("{what} of a {say} with {}", sizes.join(" and ")));
            }
        }
    }
    // 5 pen 60 rupaye ke hain, 8 pen kitne ke
    let n: Vec<usize> = (0..w.len()).filter(|i| num(w[*i])).collect();
    if n.len() == 3 && has(&["kitne", "kitna", "kitni"]) {
        let money = |i: usize| w.get(i + 1).is_some_and(|x| ["rupaye", "rupay", "rupees", "rs", "rupiye", "₹", "rs."].contains(x)) || w[i].starts_with('₹');
        let thing = |i: usize| w.get(i + 1).copied().unwrap_or("");
        let (m, o): (Vec<usize>, Vec<usize>) = n.iter().partition(|i| money(**i));
        if m.len() == 1 && o.len() == 2 && key(thing(o[0]).trim_end_matches('s')) == key(thing(o[1]).trim_end_matches('s')) && m[0] < o[1] {
            let t = thing(o[0]).trim_end_matches('s');
            return Some(format!("If {} {t}s cost {} rupees, how much do {} {t}s cost?", clean(w[o[0]]), clean(w[m[0]]), clean(w[o[1]])));
        }
    }
    // "2x + 3 = 7 solve karo", "12 × 8 kitna hota hai"
    if letters || w.iter().any(|x| ["+", "-", "−", "×", "*", "/", "÷", "x"].contains(x) || x.chars().any(|c| "+*/×÷".contains(c)) && x.chars().any(|c| c.is_ascii_digit())) {
        let rest = strip(t).replace(" aur ", " and ");
        let left = rest.split_whitespace().filter(|x| x.len() > 2 && x.chars().all(|c| c.is_ascii_alphabetic()) && !["sin", "cos", "tan", "log", "sec", "cot", "and"].contains(x)).count();
        if left == 0 && !rest.is_empty() {
            return Some(if letters { format!("solve {rest}") } else { rest });
        }
    }
    None
}

// ---------- small talk ----------

/// Friendly answers that need no model.
pub fn chat(text: &str, seed: u64) -> Option<String> {
    let t = if has_deva(text) { roman(text) } else { text.into() };
    let low = t.to_lowercase();
    let s = low.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).collect::<Vec<_>>().join(" ");
    let pick = |v: &[&str]| Some(v[seed as usize % v.len()].to_string());
    let any = |k: &[&str]| k.iter().any(|x| s == *x || s.starts_with(&format!("{x} ")) && s.split(' ').count() <= x.split(' ').count() + 2);
    if s.contains("joke") && s.split(' ').count() <= 6 || s.contains("chutkula") || s.contains("hasao") {
        let j = crate::lesson::hindi_jokes();
        return Some(format!("😄 {}", j[seed as usize % j.len()]));
    }
    if any(&["kaise ho", "kese ho", "kaisa hai", "kya haal hai", "kya hal hai", "aap kaise ho", "tum kaise ho", "aap kaise hain", "kaise hain aap", "hi kaise ho", "hello kaise ho", "aur bhai"]) {
        return pick(&["Main ekdum mast! Aap batao, aaj kya seekhna hai?", "Bilkul badhiya! Poochho, kaunsa topic clear karna hai?"]);
    }
    if any(&["tum kaun ho", "aap kaun ho", "kaun ho tum", "aap kaun hain", "tumhara naam kya hai", "aapka naam kya hai", "tera naam kya hai", "tum kya kar sakte ho", "aap kya kar sakte ho", "tum kya kya kar sakte ho", "aap kya kya kar sakte ho", "tu kaun hai"]) {
        return Some("**Main Wren hoon, aapka padhai wala dost.** Main phone par hi chalta hoon, bina internet ke.\n\n- Koi bhi topic samajhna ho: “gravity samjhao”\n- Maths: “2x + 3 = 7 solve karo”\n- Video, notes, slides ya quiz: “magnets par video banao”\n- Joke bhi sunata hoon!".into());
    }
    if any(&["shukriya", "dhanyavad", "dhanyawad", "thank you", "thanks", "thanku", "bahut shukriya", "bahut badhiya", "mast", "badhiya", "great", "wah", "waah", "nice"]) {
        return pick(&["Mazaa aaya! Aage kya seekhein?", "Aapka swagat hai! Aur kuch poochhna hai?"]);
    }
    if any(&["namaste", "namaskar", "namaskaar", "salaam", "salam", "assalamualaikum", "assalam o alaikum", "sat sri akal", "ram ram", "hello", "hi", "hey", "hii", "hlo", "good morning", "suprabhat"]) {
        return pick(&["Namaste! Aaj kya seekhna hai?", "Hello ji! Koi topic bolo, main samjhata hoon."]);
    }
    if any(&["bye", "alvida", "phir milenge", "fir milte hain", "good night", "shubh ratri", "chalo bye"]) {
        return pick(&["Bye bye! Phir milte hain. Padhte raho!", "Alvida! Kal phir kuch naya seekhenge."]);
    }
    if any(&["haan", "ok", "okay", "theek hai", "thik hai", "acha", "accha", "achha", "samajh gaya", "samajh gayi", "samajh aa gaya"]) {
        return pick(&["Badhiya! Ab quiz ho jaaye? Bolo “quiz lo”.", "Super! Agla topic kaunsa?"]);
    }
    if any(&["samajh nahi aaya", "samajh nahi aya", "nahi samjha", "nahi samjhi", "samajh me nahi aaya", "samajh mein nahi aaya"]) {
        return Some("Koi baat nahi! Bolo “chhote bachhe ki tarah samjhao” ya “iska video banao”, main aur aasaan karke bataunga.".into());
    }
    None
}

/// The caveman speaks Hinglish too.
pub fn caveman(s: &str) -> String {
    const DROP: &[&str] = &["hai", "hain", "hota", "hoti", "hote", "toh", "bhi", "hi", "ko", "ka", "ki", "ke", "yaani", "bilkul", "matlab", "kyunki", "isliye", "aur"];
    let v: Vec<String> = s.split_whitespace().filter_map(|w| {
        let b = w.trim_end_matches(|c: char| !c.is_alphanumeric());
        let end = &w[b.len()..];
        let low = b.to_lowercase();
        if DROP.contains(&low.as_str()) {
            return (!end.is_empty()).then(|| format!("\u{8}{end}"));
        }
        Some(format!("{}{end}", match low.as_str() { "aap" | "aapka" | "aapke" | "aapki" | "hum" => "tum", "main" | "mera" | "meri" => "hum", "bahut" => "bahut bahut", _ => b }))
    }).collect();
    let o = v.join(" ").replace(" \u{8}", "").replace('\u{8}', "");
    let mut up = true;
    o.chars().map(|c| {
        let r = if up && c.is_alphabetic() { c.to_uppercase().next().unwrap_or(c) } else { c };
        if c.is_alphanumeric() { up = false } else if ".!?".contains(c) { up = true }
        r
    }).collect()
}

// ---------- worked sums ----------

/// The solver's steps in Hinglish. {} stands for anything.
const STEPS: &str = include_str!("../assets/steps-hi.txt");

fn pairs() -> &'static std::sync::Mutex<HashMap<String, String>> {
    static P: OnceLock<std::sync::Mutex<HashMap<String, String>>> = OnceLock::new();
    P.get_or_init(Default::default)
}
/// Remembers the Hinglish of a sentence the solver has just written in English.
pub fn pair(en: &str, hi: &str) {
    let mut p = pairs().lock().unwrap_or_else(|e| e.into_inner());
    if !p.contains_key(en) {
        p.insert(en.into(), hi.into());
    }
}
pub fn step(s: &str) -> String {
    if let Some(h) = pairs().lock().unwrap_or_else(|e| e.into_inner()).get(s) {
        return h.clone();
    }
    static T: OnceLock<Vec<(Vec<&'static str>, &'static str)>> = OnceLock::new();
    let t = T.get_or_init(|| STEPS.lines().filter_map(|l| l.split_once(" | ")).map(|(a, b)| (a.split("{}").collect(), b)).collect());
    'next: for (parts, hi) in t {
        let mut got = vec![];
        let Some(mut rest) = s.strip_prefix(parts[0]) else { continue };
        for (i, p) in parts[1..].iter().enumerate() {
            let last = i + 2 == parts.len();
            let at = if last { if p.is_empty() { Some(rest.len()) } else { rest.ends_with(p).then(|| rest.len() - p.len()) } } else { rest.find(p) };
            let Some(at) = at else { continue 'next };
            got.push(&rest[..at]);
            rest = &rest[at + p.len()..];
        }
        if !rest.is_empty() {
            continue;
        }
        let mut o = hi.to_string();
        for (i, g) in got.iter().enumerate() {
            o = o.replace(&format!("{{{}}}", i + 1), g);
        }
        // "power rule lagao" starts a sentence; "x = 3" is maths and stays small
        let first = o.split(' ').next().unwrap_or("");
        return if first.len() > 2 && first.chars().all(|c| c.is_ascii_lowercase()) { crate::lesson::first_up(&o) } else { o };
    }
    s.into()
}

// ---------- saying it ----------

const N: [&str; 100] = ["शून्य", "एक", "दो", "तीन", "चार", "पांच", "छह", "सात", "आठ", "नौ", "दस", "ग्यारह", "बारह", "तेरह", "चौदह", "पंद्रह", "सोलह", "सत्रह", "अठारह", "उन्नीस", "बीस", "इक्कीस", "बाईस", "तेईस", "चौबीस", "पच्चीस", "छब्बीस", "सत्ताईस", "अट्ठाईस", "उनतीस", "तीस", "इकतीस", "बत्तीस", "तैंतीस", "चौंतीस", "पैंतीस", "छत्तीस", "सैंतीस", "अड़तीस", "उनतालीस", "चालीस", "इकतालीस", "बयालीस", "तैंतालीस", "चवालीस", "पैंतालीस", "छियालीस", "सैंतालीस", "अड़तालीस", "उनचास", "पचास", "इक्यावन", "बावन", "तिरेपन", "चौवन", "पचपन", "छप्पन", "सत्तावन", "अट्ठावन", "उनसठ", "साठ", "इकसठ", "बासठ", "तिरसठ", "चौंसठ", "पैंसठ", "छियासठ", "सड़सठ", "अड़सठ", "उनहत्तर", "सत्तर", "इकहत्तर", "बहत्तर", "तिहत्तर", "चौहत्तर", "पचहत्तर", "छिहत्तर", "सतहत्तर", "अठहत्तर", "उनासी", "अस्सी", "इक्यासी", "बयासी", "तिरासी", "चौरासी", "पचासी", "छियासी", "सत्तासी", "अट्ठासी", "नवासी", "नब्बे", "इक्यानवे", "बानवे", "तिरानवे", "चौरानवे", "पंचानवे", "छियानवे", "सत्तानवे", "अट्ठानवे", "निन्यानवे"];
pub fn number(n: u64, year: bool) -> String {
    if year && (1100..2000).contains(&n) {
        let r = n % 100;
        return format!("{} सौ{}", N[(n / 100) as usize], if r == 0 { String::new() } else { format!(" {}", N[r as usize]) });
    }
    let mut o = vec![];
    let mut n = n;
    for (k, w) in [(10_000_000, "करोड़"), (100_000, "लाख"), (1000, "हज़ार"), (100, "सौ")] {
        if n >= k {
            o.push(format!("{} {w}", number(n / k, false)));
            n %= k;
        }
    }
    if n > 0 || o.is_empty() {
        o.push(N[n as usize].into());
    }
    o.join(" ")
}

/// English words spelled the way they sound, so the Hindi voice says them right. Only the voice sees this.
fn english_sounds(s: &str) -> String {
    static S: OnceLock<HashMap<&'static str, &'static str>> = OnceLock::new();
    let m = S.get_or_init(|| include_str!("../assets/say.txt").lines().filter_map(|l| l.split_once(' ')).collect());
    let mut o = String::new();
    let mut w = String::new();
    for c in s.chars().chain(['\0']) {
        if c.is_ascii_alphabetic() {
            w.push(c);
            continue;
        }
        if !w.is_empty() {
            // "DNA", "x" and "F = ma" are read letter by letter further on
            let code = w.len() > 1 && w.chars().all(|c| c.is_ascii_uppercase());
            o += if code || w.len() < 2 { &w } else { m.get(w.to_lowercase().as_str()).unwrap_or(&w.as_str()) };
            w.clear();
        }
        if c != '\0' {
            o.push(c);
        }
    }
    o
}

/// Right spelling, wrong word: these only show in the whole sentence ("seedhi" is straight, but also a ladder).
const CONTEXT: &[(&str, &str)] = &[
    (" है की ", " है कि "), (" हैं की ", " हैं कि "), ("समझाया की ", "समझाया कि "), ("सीखते हैं की ", "सीखते हैं कि "), ("नहीं होती की ", "नहीं होती कि "), ("न चले की ", "न चले कि "), ("नहीं बोलता की ", "नहीं बोलता कि "), ("हुई नहीं की ", "हुई नहीं कि "),
    ("घूमी हुई सीधी", "घूमी हुई सीढ़ी"), ("नहीं, सीधी की तरह", "नहीं, सीढ़ी की तरह"), ("pएच", "पी एच"), ("इस सीधी की", "इस सीढ़ी की"), ("सीधी को सीढ़ी", "सीढ़ी को सीढ़ी"), (" गुणा a", " गुणा ए"), (" बटा दो a", " बटा दो ए"), ("चार एसी बटा", "चार ए सी बटा"), ("a स्क्वेयर", "ए स्क्वेयर"), ("a एक्स", "ए एक्स"),
    ("का थे एंड", "का द एंड"), ("एक,पचास", "एक इज़ टू पचास"), ("तो माप का", "तो मैप का"), ("और माप में", "और मैप में"), ("साधे", "साढ़े"), ("गिना भूल", "गिनना भूल"), ("तीन डी शेप्स", "थ्री डी शेप्स"), ("मोहनजो-डरो", "मोहनजोदड़ो"), ("कीचड़ भारी", "कीचड़ भरी"),
    ("पत्तियों में लपेट", "पट्टियों में लपेट"), ("गई भी अब", "गाय भी अब"), ("को उधर मत", "को उधार मत"), ("सिर्फ दांत सको", "सिर्फ डांट सको"), ("पता पूरा दिन", "पत्ता पूरा दिन"), ("बैल ने", "बेल ने"), ("फैल हु", "फेल हु"), ("ट्राई, फैल", "ट्राई, फेल"), ("ज़ीरो का उसे", "ज़ीरो का यूज़"),
    ("हवा भारी होती", "हवा भरी होती"), ("हज़ार टोन", "हज़ार टन"), ("सिलाई का सम्मान", "सिलाई का सामान"), ("टीबीस", "टी ट्वेंटी"), ("दो बराबर प्रेज़ेंट", "डू बराबर प्रेज़ेंट"), ("रन, इट, थिंक, इस", "रन, ईट, थिंक, इज़"), ("साइबरक्राइम.गव.इन", "साइबरक्राइम डॉट गव डॉट इन"), ("साइबरक्राइम. गव. इन", "साइबरक्राइम डॉट गव डॉट इन"), ("डॉ.", "डॉक्टर"), ("एम. एस.", "एम एस"), ("बी. आर.", "बी आर"),
];
/// A Hinglish or Hindi line, ready for the voice: Devanagari, numbers and symbols as words.
pub fn spoken(s: &str) -> String {
    CONTEXT.iter().fold(spelled(&told_apart(s)), |t, (a, b)| t.replace(a, b))
}
/// "is", "the", "to", "do", "me", "main" and "hat" are words in both languages. The words beside them tell which.
fn told_apart(s: &str) -> String {
    const LOW: [(char, &str); 9] = [('₂', "two"), ('₃', "three"), ('₄', "four"), ('₅', "five"), ('₆', "six"), ('₇', "seven"), ('₈', "eight"), ('₉', "nine"), ('₁', "one")];
    let mut t = s.replace("₁₂", " twelve ").replace("₁₀", " ten ").replace("₁₁", " eleven ").replace("o'clock", "o clock").replace("V3", "V three");
    for (c, w) in LOW {
        if t.contains(c) {
            t = t.replace(c, &format!(" {w} "));
        }
    }
    let w: Vec<&str> = t.split(' ').collect();
    let bare = |x: &str| x.trim_matches(|c: char| !c.is_alphanumeric()).to_lowercase();
    let end = |x: &str| x.ends_with(['.', ',', '?', '!', ':', ';']);
    // the nearest real word on each side, inside the same clause
    let next = |i: usize| if end(w[i]) { None } else { w[i + 1..].iter().find(|x| !x.is_empty()).copied() };
    let prev = |i: usize| w[..i].iter().rev().find(|x| !x.is_empty()).filter(|x| !end(x)).copied();
    let english = |x: &str| { let b = bare(x); x.chars().next().is_some_and(char::is_uppercase) || dict().english.contains(b.as_str()) && !dict().deva.contains_key(b.as_str()) };
    let one = |x: Option<&str>, v: &[&str]| x.is_some_and(|x| v.contains(&bare(x).as_str()));
    (0..w.len()).map(|i| {
        let b = bare(w[i]);
        let new = match b.as_str() {
            // "ghar the" ends a clause; "the Sun" and "The kisi …" don't
            "the" if prev(i).is_none() || one(next(i), &["main"]) || next(i).is_some_and(english) => "zthe",
            "is" if one(next(i), &["written", "sung", "being", "a", "an", "the", "black", "over", "dash", "not", "ban", "busy", "tired", "called", "made", "built", "eaten", "am"]) || one(prev(i), &["he", "she", "it", "birthday", "that", "who", "what", "there"]) || w[i].ends_with(',') && one(w.get(i + 1).copied(), &["am", "are", "was"]) => "ziz",
            "to" if one(prev(i), &["said", "asked", "equal", "application", "going", "want", "speak", "listen", "how"]) || one(next(i), &["me", "be", "the", "a", "go", "him", "her", "them", "school"]) => "ztoo",
            "do" if one(next(i), &["you", "we", "they", "i", "not", "hat"]) || one(prev(i), &["where", "what", "how", "why", "when"]) => "zdoo",
            "me" if one(prev(i), &["to", "said", "asked", "told", "give", "grant", "help", "tell", "ka"]) => "zmee",
            "main" if one(next(i), &["baat", "baatein", "point", "points", "difference", "causes", "cause", "features", "life", "part", "parts", "reason", "reasons", "hissa", "hisse", "idea", "road", "type", "types"]) => "zmayn",
            "hat" if one(next(i), &["jaata", "jaati", "jaate", "jaayega", "jaayenge", "gaya", "gaye", "kar", "jao"]) => "zhat",
            "man" if one(prev(i), &["honest", "old", "young", "good", "a", "the", "spider", "iron"]) => "zman",
            "hi" if w[i].starts_with('H') && one(next(i), &["ya", "or"]) => "zhaai",
            _ => return w[i].to_string(),
        };
        let from = w[i].find(char::is_alphanumeric).unwrap_or(0);
        format!("{}{new}{}", &w[i][..from], w[i][from..].trim_start_matches(char::is_alphanumeric))
    }).collect::<Vec<_>>().join(" ")
}
/// The signs of higher maths as words: "∫₀^(π/2) sin⁻¹x dx" is "integral 0 se π/2 tak sin inverse x d x".
fn signs(s: &str) -> String {
    const UP: &str = "⁰¹²³⁴⁵⁶⁷⁸⁹⁻⁺ⁿˣᵃ⁽⁾";
    const UPS: &str = "0123456789-+nxa()";
    const LOW: &str = "₀₁₂₃₄₅₆₇₈₉₋ᵢ";
    const LOWS: &str = "0123456789-i";
    let c: Vec<char> = s.chars().collect();
    let at = |set: &str, plain: &str, c: char| set.chars().position(|x| x == c).and_then(|i| plain.chars().nth(i));
    let word = |t: &str| t.replace('-', " minus ").replace('+', " plus ").replace(['(', ')'], " ");
    let mut o = String::new();
    let mut i = 0;
    while i < c.len() {
        if c[i] == '∫' || c[i] == ']' && c.get(i + 1).is_some_and(|x| at(LOW, LOWS, *x).is_some()) {
            let sum = c[i] == '∫';
            i += 1;
            let mut lo = String::new();
            while let Some(d) = c.get(i).and_then(|x| at(LOW, LOWS, *x)) {
                lo.push(d);
                i += 1;
            }
            let mut hi = String::new();
            while let Some(d) = c.get(i).and_then(|x| at(UP, UPS, *x)) {
                hi.push(d);
                i += 1;
            }
            if hi.is_empty() && !lo.is_empty() && c.get(i) == Some(&'^') {
                i += 1;
                if c.get(i) == Some(&'(') {
                    let mut depth = 0;
                    while i < c.len() {
                        depth += (c[i] == '(') as i32 - (c[i] == ')') as i32;
                        i += 1;
                        if depth == 0 {
                            break;
                        }
                        if !(depth == 1 && c[i - 1] == '(') {
                            hi.push(c[i - 1]);
                        }
                    }
                } else {
                    while i < c.len() && !c[i].is_whitespace() {
                        hi.push(c[i]);
                        i += 1;
                    }
                }
            }
            o += if sum { " integral " } else { " " };
            if !lo.is_empty() {
                o += &format!("{} se {} tak ", word(&lo), word(&hi));
            }
            continue;
        }
        if at(UP, UPS, c[i]).is_some() && !(matches!(c[i], '²' | '³') && !c.get(i + 1).is_some_and(|n| at(UP, UPS, *n).is_some())) {
            let mut t = String::new();
            while let Some(d) = c.get(i).and_then(|x| at(UP, UPS, *x)) {
                t.push(d);
                i += 1;
            }
            // a charge like H⁺ is not a power
            o += &if t == "-1" && ["sin", "cos", "tan"].iter().any(|f| o.ends_with(f)) { " inverse ".into() } else if t == "+" || t == "-" { word(&t) } else { format!(" ki power {} ", word(&t)) };
            continue;
        }
        if let Some(d) = at(LOW, LOWS, c[i]).filter(|_| i > 0 && c[i - 1].is_alphabetic() && !s.contains(['→']) ) {
            o += &format!(" {d} ");
            i += 1;
            continue;
        }
        match c[i] {
            '′' => o += " dash ",
            '^' => o += " ki power ",
            'Σ' => o += " sum of ",
            '∞' => o += " infinity ",
            '∪' => o += " aur ",
            '≤' => o += " se chhota ya barabar ",
            '≥' => o += " se bada ya barabar ",
            '|' if i > 0 && c[i - 1].is_alphanumeric() && c.get(i + 1).is_some_and(|n| n.is_alphabetic()) => o += " given ",
            // a determinant is pointed at, not read out
            '|' if c[i + 1..].iter().position(|x| *x == '|').is_some_and(|k| c[i + 1..i + 1 + k].contains(&';')) => {
                o += " determinant ";
                i += c[i + 1..].iter().position(|x| *x == '|').unwrap() + 1;
            }
            '|' => o.push(' '),
            // "dx" at the end of an integral
            'd' if (i == 0 || !c[i - 1].is_alphabetic()) && c.get(i + 1).is_some_and(|n| "xythV".contains(*n)) && !c.get(i + 2).is_some_and(|n| n.is_alphabetic()) => {
                o += &format!(" d {} ", c[i + 1]);
                i += 1;
            }
            // log of something, not "log", people
            'l' | 'L' if (i == 0 || !c[i - 1].is_alphabetic()) && (c[i..].starts_with(&['l', 'n']) || c.get(i + 1) == Some(&'o') && c.get(i + 2) == Some(&'g')) && {
                let k = if c[i + 1] == 'n' { i + 2 } else { i + 3 };
                let rest: String = c[k..].iter().take(5).collect();
                rest.starts_with(['(', '|']) || rest.starts_with(' ') && (rest[1..].starts_with(|x: char| x.is_ascii_digit() || "π(|".contains(x)) || ["sin", "cos", "tan", "x ", "y "].iter().any(|f| rest[1..].starts_with(f)))
            } => {
                o += " logarithm ";
                i += if c[i + 1] == 'n' { 2 } else { 3 };
                continue;
            }
            x => o.push(x),
        }
        i += 1;
    }
    o
}
fn spelled(s: &str) -> String {
    let mut s = signs(s).replace("**", "").replace(['`', '_', '"', '“', '”', '’', '(', ')'], " ").replace("BCE", "बी सी ई").replace("CE.", "सी ई.").replace("mc²", "m c²").replace("ax²", "a x²").replace("bx", "b x").replace("km/s", "kilometre per second").replace("m/s", "metre per second");
    for (a, b) in [("CO₂", " सी ओ टू "), ("H₂O", " एच टू ओ "), ("O₂", " ओ टू "), ("→", ", फिर "), ("=", " बराबर "), ("×", " गुणा "), ("÷", " भाग "), ("+", " प्लस "), ("−", " माइनस "), ("±", " प्लस माइनस "), ("%", " प्रतिशत "), ("°C", " डिग्री सेल्सियस "), ("°", " डिग्री "), ("₹", " रुपये "), ("²", " स्क्वेयर "), ("³", " क्यूब "), ("√", " रूट "), ("π", " पाई "), ("⁺", " प्लस "), ("&", " और "), ("/", " बटा "), ("…", ". ")] {
        s = s.replace(a, b);
    }
    // whole English sentences, before their little words are taken for Hindi ("the" is also थे)
    for (a, b) in [("The happy dog barked loudly", "द हैप्पी डॉग बार्क्ड लाउडली"), ("I will study tomorrow", "आई विल स्टडी टुमॉरो"), ("I am eating", "आई एम ईटिंग"), ("I have eaten", "आई हैव ईटन"), ("I will walk", "आई विल वॉक"), ("I walked", "आई वॉक्ड"), ("I walk", "आई वॉक"), ("She has finished", "शी हैज़ फिनिश्ड"), ("Her smile was sunshine", "हर स्माइल वॉज़ सनशाइन"), ("The leaves danced", "द लीव्स डांस्ड"), ("I think, therefore I am", "आई थिंक, देयरफोर आई एम"), ("My cow", "माय काउ"), ("Present perfect", "प्रेज़ेंट परफेक्ट"), ("Big Bang", "बिग बैंग"), ("Quit India", "क्विट इंडिया"), ("(in, under)", "इन, अंडर"), ("(he, it)", "ही, इट"), ("House of Wisdom", "हाउस ऑफ विज़डम"), ("A for artery, A for away", "ए फॉर आर्टरी, ए फॉर अवे"), ("A for Artery, A for Away", "ए फॉर आर्टरी, ए फॉर अवे"), ("red car", "रेड कार"), ("runs quickly", "रन्स क्विकली"), ("South pole", "साउथ पोल"), ("south pole", "साउथ पोल")] {
        s = s.replace(a, b);
    }
    let s = english_sounds(&deva(&s));
    let c: Vec<char> = s.chars().collect();
    let (mut o, mut i) = (String::new(), 0);
    while i < c.len() {
        if !c[i].is_ascii_digit() {
            // letters on their own are read by name: "x", "DNA"
            if c[i].is_ascii_uppercase() || c[i].is_ascii_alphabetic() && !c.get(i + 1).is_some_and(|n| n.is_ascii_alphabetic()) && (i == 0 || !c[i - 1].is_ascii_alphabetic()) {
                let a = i;
                while i < c.len() && c[i].is_ascii_alphabetic() {
                    i += 1;
                }
                let w: String = c[a..i].iter().collect();
                if w.len() == 1 || w.len() < 6 && w.chars().all(|c| c.is_ascii_uppercase()) && !["NASA", "ISRO", "AIDS", "NEET", "RAM", "CUET", "PIN", "FANBOYS", "PEEL"].contains(&w.as_str()) {
                    o += &w.to_lowercase().chars().map(letter).collect::<Vec<_>>().join(" ");
                } else {
                    // RAM, ISRO and NEET are words
                    o += &english_sounds(&w.to_lowercase());
                }
                continue;
            }
            o.push(c[i]);
            i += 1;
            continue;
        }
        let a = i;
        while i < c.len() && (c[i].is_ascii_digit() || c[i] == ',' && c.get(i + 1).is_some_and(char::is_ascii_digit)) {
            i += 1;
        }
        let d: String = c[a..i].iter().filter(|c| **c != ',').collect();
        o += &match d.parse::<u64>() { Ok(n) if d.len() <= 9 => number(n, d.len() == 4 && !c[a..i].contains(&',')), _ => d.chars().filter_map(|x| x.to_digit(10)).map(|x| N[x as usize]).collect::<Vec<_>>().join(" ") };
        if c.get(i) == Some(&'.') && c.get(i + 1).is_some_and(char::is_ascii_digit) {
            i += 1;
            o += " पॉइंट";
            while i < c.len() && c[i].is_ascii_digit() {
                o += &format!(" {}", N[c[i].to_digit(10).unwrap() as usize]);
                i += 1;
            }
        }
        if c.get(i).is_some_and(|c| c.is_alphabetic()) {
            o.push(' ');
        }
    }
    let o = o.replace('।', ".").replace(" .", ".").replace(" ,", ",").replace([':', ';', '–', '—'], ",");
    o.split_whitespace().collect::<Vec<_>>().join(" ").trim_start_matches([',', ' ']).to_string()
}
pub(crate) fn letter(c: char) -> &'static str {
    const L: [&str; 26] = ["ए", "बी", "सी", "डी", "ई", "एफ", "जी", "एच", "आई", "जे", "के", "एल", "एम", "एन", "ओ", "पी", "क्यू", "आर", "एस", "टी", "यू", "वी", "डब्ल्यू", "एक्स", "वाई", "ज़ेड"];
    c.is_ascii_lowercase().then(|| L[(c as u8 - b'a') as usize]).unwrap_or("")
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn writes_hindi() {
        assert_eq!(deva("Plants apna khana khud pakate hain."), "Plants अपना खाना खुद पकाते हैं।");
        assert_eq!(bare(&deva("use rokta hai aur phone use karo")), "उसे रोकता है और phone use करो");
        assert_eq!(roman("गुरुत्वाकर्षण क्या है"), "gurutvakarshan kya hai");
    }
    #[test]
    fn knows_hinglish_from_english() {
        for s in ["gravity samjhao", "photosynthesis kya hai", "2x + 3 = 7 solve karo", "mujhe ek video chahiye", "magnets par video banao", "kaise ho"] {
            assert!(is_hinglish(s), "{s}");
        }
        for s in ["explain gravity", "what is the par value of a bond", "make a video about atoms", "who is Ho Chi Minh", "solve 2x + 3 = 7", "do you like tea?"] {
            assert!(!is_hinglish(s), "{s}");
        }
    }
    #[test]
    fn understands_requests() {
        for (a, b) in [
            ("magnets par ek video banao", "make a video about magnets"),
            ("mujhe photosynthesis ke notes bana do", "make handwritten notes about photosynthesis"),
            ("solar system par ppt banao", "make a presentation about solar system"),
            ("iska video banao", "make a video about this"),
            ("mera quiz lo atoms par", "quiz me on atoms"),
            ("gravity caveman ki tarah samjhao", "gravity like a caveman"),
            ("80 ka 25% kitna hota hai", "25% of 80"),
            ("2x + 3 = 7 solve karo", "solve 2x + 3 = 7"),
            ("144 ka square root kya hai", "square root of 144"),
            ("12 aur 18 ka lcm nikalo", "LCM of 12 and 18"),
            ("agar 5 pen 60 rupaye ke hain toh 8 pen kitne ke honge", "If 5 pens cost 60 rupees, how much do 8 pens cost?"),
            ("jungle mein sher ki photo banao", "draw lion in jungle"),
            ("चुंबक पर वीडियो बनाओ", "make a video about chumbak"),
        ] {
            assert_eq!(english(a).as_deref(), Some(b), "{a}");
        }
    }
    #[test]
    fn says_numbers() {
        assert_eq!(number(1947, true), "उन्नीस सौ सैंतालीस");
        assert_eq!(number(150_000, false), "एक लाख पचास हज़ार");
        assert_eq!(spoken("1947 mein"), "उन्नीस सौ सैंतालीस में");
        assert_eq!(spoken("71% paani, DNA aur x"), "इकहत्तर प्रतिशत पानी, डी एन ए और एक्स");
    }
    #[test]
    fn translates_steps() {
        assert_eq!(step("Divide both sides by 2."), "Dono taraf ko 2 se divide karo.");
        assert_eq!(step("Something new."), "Something new.");
    }
}
#[cfg(test)]
mod higher_maths {
    use super::*;
    #[test]
    fn is_read_as_words() {
        for (a, b) in [("∫₀^(π/2) sin x dx", "इंटीग्रल शून्य से पाई बटा दो तक साइन एक्स डी एक्स"), ("log 2 sirf ek number hai", "लॉग दो सिर्फ एक नंबर है"), ("P(A|E₁)", "पी ए गिवेन ई वन"), ("tan⁻¹ x", "टैन इन्वर्स एक्स"), ("Bahut log aaye", "बहुत लोग आए")] {
            assert_eq!(spoken(a).trim_end_matches('.'), b);
        }
        // nothing is left that the voice can't say
        for q in ["Evaluate the integral of ln(1 + tan x) from 0 to π/4", "Solve the differential equation dy/dx + 2y/x = x^2", "Evaluate ∫ x^2 e^x dx", "Find the maximum volume of a cone inscribed in a sphere of radius R"] {
            let s = crate::solve::solve(q).unwrap();
            for b in crate::tutor::script(&crate::tutor::solved_lesson_hi(&s, 1, Lang::Hinglish), crate::lesson::Style::Normal) {
                let t = crate::lecture::talk_hi(&crate::lecture::plain(&b.say));
                assert!(!t.chars().any(|c| "∫₀₁^|Σ′".contains(c)) && !t.contains("लोग "), "{t}");
            }
        }
    }
}
