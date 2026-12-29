//! Physics, geometry, money and chemistry questions: finds the numbers and units in a sentence,
//! picks the one formula that uses them all, and solves it exactly.
use crate::{maths::*, solve::{numbers, solve_for, spoken, st, Pic, Solved, Step}};

fn done(topic: &'static str, title: impl Into<String>, steps: Vec<Step>, answer: impl Into<String>, tip: &'static str) -> Option<Solved> {
    Some(Solved { title: title.into(), topic, steps, answer: answer.into(), tip, ..Default::default() })
}

// ---------- units ----------

/// (spelling, what it measures, how many base units: top/bottom)
const UNITS: &[(&str, &str, i128, i128)] = &[
    ("km/h", "speed", 5, 18), ("kmph", "speed", 5, 18), ("km/hr", "speed", 5, 18), ("kph", "speed", 5, 18), ("kilometres per hour", "speed", 5, 18), ("kilometers per hour", "speed", 5, 18), ("km per hour", "speed", 5, 18), ("mph", "speed", 1397, 3125), ("miles per hour", "speed", 1397, 3125),
    ("m/s^2", "acc", 1, 1), ("m/s2", "acc", 1, 1), ("ms^-2", "acc", 1, 1), ("m/s/s", "acc", 1, 1), ("metres per second squared", "acc", 1, 1), ("meters per second squared", "acc", 1, 1), ("cm/s^2", "acc", 1, 100),
    ("km/s", "speed", 1000, 1), ("cm/s", "speed", 1, 100), ("m/s", "speed", 1, 1), ("ms^-1", "speed", 1, 1), ("metres per second", "speed", 1, 1), ("meters per second", "speed", 1, 1), ("m per second", "speed", 1, 1), ("knots", "speed", 463, 900),
    ("kg/m^3", "density", 1, 1), ("kg/m3", "density", 1, 1), ("g/cm^3", "density", 1000, 1), ("g/cm3", "density", 1000, 1), ("g/ml", "density", 1000, 1),
    ("j/kg°c", "heatcap", 1, 1), ("j/kg c", "heatcap", 1, 1), ("j/kgk", "heatcap", 1, 1), ("j/kg k", "heatcap", 1, 1), ("j/(kg·k)", "heatcap", 1, 1), ("j/(kg*k)", "heatcap", 1, 1), ("j/(kg k)", "heatcap", 1, 1), ("j/kg.k", "heatcap", 1, 1), ("j/g°c", "heatcap", 1000, 1), ("j/kg", "latent", 1, 1), ("n/m", "spring", 1, 1), ("n/cm", "spring", 100, 1),
    ("n m", "torque", 1, 1), ("nm", "length", 1, 1_000_000_000), ("kwh", "energy", 3_600_000, 1), ("kilowatt hours", "energy", 3_600_000, 1), ("mj", "energy", 1_000_000, 1), ("kj", "energy", 1000, 1), ("kilojoules", "energy", 1000, 1), ("joules", "energy", 1, 1), ("joule", "energy", 1, 1), ("j", "energy", 1, 1), ("kcal", "energy", 4184, 1), ("calories", "energy", 523, 125),
    ("kw", "power", 1000, 1), ("mw", "power", 1_000_000, 1), ("kilowatts", "power", 1000, 1), ("watts", "power", 1, 1), ("watt", "power", 1, 1), ("w", "power", 1, 1), ("horsepower", "power", 746, 1), ("hp", "power", 746, 1),
    ("kn", "force", 1000, 1), ("newtons", "force", 1, 1), ("newton", "force", 1, 1), ("n", "force", 1, 1),
    ("kpa", "pressure", 1000, 1), ("mpa", "pressure", 1_000_000, 1), ("pascals", "pressure", 1, 1), ("pascal", "pressure", 1, 1), ("pa", "pressure", 1, 1), ("atm", "pressure", 101_325, 1), ("bar", "pressure", 100_000, 1), ("mmhg", "pressure", 133_322, 1000),
    ("kv", "volt", 1000, 1), ("mv", "volt", 1, 1000), ("volts", "volt", 1, 1), ("volt", "volt", 1, 1), ("v", "volt", 1, 1), ("ma", "amp", 1, 1000), ("milliamps", "amp", 1, 1000), ("amperes", "amp", 1, 1), ("ampere", "amp", 1, 1), ("amps", "amp", 1, 1), ("amp", "amp", 1, 1), ("a", "amp", 1, 1),
    ("kω", "ohm", 1000, 1), ("ohms", "ohm", 1, 1), ("ohm", "ohm", 1, 1), ("ω", "ohm", 1, 1), ("coulombs", "charge", 1, 1), ("coulomb", "charge", 1, 1), ("μc", "charge", 1, 1_000_000), ("µc", "charge", 1, 1_000_000), ("c", "charge", 1, 1),
    ("farads", "farad", 1, 1), ("μf", "farad", 1, 1_000_000), ("µf", "farad", 1, 1_000_000), ("microfarads", "farad", 1, 1_000_000), ("tesla", "tesla", 1, 1), ("t", "tesla", 1, 1),
    ("khz", "freq", 1000, 1), ("mhz", "freq", 1_000_000, 1), ("hertz", "freq", 1, 1), ("hz", "freq", 1, 1),
    ("moles", "mole", 1, 1), ("mole", "mole", 1, 1), ("mol", "mole", 1, 1),
    ("cm^2", "area", 1, 10_000), ("mm^2", "area", 1, 1_000_000), ("km^2", "area", 1_000_000, 1), ("m^2", "area", 1, 1), ("square metres", "area", 1, 1), ("square meters", "area", 1, 1), ("square cm", "area", 1, 10_000), ("cm2", "area", 1, 10_000), ("m2", "area", 1, 1), ("hectares", "area", 10_000, 1), ("acres", "area", 40_468_564_224, 10_000_000), ("acre", "area", 40_468_564_224, 10_000_000), ("hectare", "area", 10_000, 1), ("square feet", "area", 145_161, 1_562_500),
    ("cm^3", "volume", 1, 1_000_000), ("m^3", "volume", 1, 1), ("cubic metres", "volume", 1, 1), ("cubic meters", "volume", 1, 1), ("cubic cm", "volume", 1, 1_000_000), ("litres", "volume", 1, 1000), ("liters", "volume", 1, 1000), ("litre", "volume", 1, 1000), ("liter", "volume", 1, 1000), ("ml", "volume", 1, 1_000_000), ("millilitres", "volume", 1, 1_000_000), ("milliliters", "volume", 1, 1_000_000), ("l", "volume", 1, 1000), ("gallons", "volume", 473_176_473, 125_000_000_000), ("gallon", "volume", 473_176_473, 125_000_000_000), ("cups", "volume", 473_176_473, 2_000_000_000_000), ("cup", "volume", 473_176_473, 2_000_000_000_000),
    ("kilometres", "length", 1000, 1), ("kilometers", "length", 1000, 1), ("kilometre", "length", 1000, 1), ("kilometer", "length", 1000, 1), ("km", "length", 1000, 1), ("centimetres", "length", 1, 100), ("centimeters", "length", 1, 100), ("cm", "length", 1, 100), ("millimetres", "length", 1, 1000), ("millimeters", "length", 1, 1000), ("mm", "length", 1, 1000), ("metres", "length", 1, 1), ("meters", "length", 1, 1), ("metre", "length", 1, 1), ("meter", "length", 1, 1), ("m", "length", 1, 1),
    ("miles", "length", 201_168, 125), ("mile", "length", 201_168, 125), ("feet", "length", 381, 1250), ("foot", "length", 381, 1250), ("ft", "length", 381, 1250), ("inches", "length", 127, 5000), ("inch", "length", 127, 5000), ("yards", "length", 1143, 1250), ("yard", "length", 1143, 1250), ("light years", "length", 9_460_730_472_580_800, 1), ("light year", "length", 9_460_730_472_580_800, 1),
    ("kilograms", "mass", 1, 1), ("kilogram", "mass", 1, 1), ("kg", "mass", 1, 1), ("grams", "mass", 1, 1000), ("gram", "mass", 1, 1000), ("mg", "mass", 1, 1_000_000), ("g", "mass", 1, 1000), ("tonnes", "mass", 1000, 1), ("tonne", "mass", 1000, 1), ("tons", "mass", 1000, 1), ("pounds", "mass", 45_359_237, 100_000_000), ("pound", "mass", 45_359_237, 100_000_000), ("lbs", "mass", 45_359_237, 100_000_000), ("lb", "mass", 45_359_237, 100_000_000), ("ounces", "mass", 45_359_237, 1_600_000_000), ("ounce", "mass", 45_359_237, 1_600_000_000), ("oz", "mass", 45_359_237, 1_600_000_000),
    ("hours", "time", 3600, 1), ("hour", "time", 3600, 1), ("hrs", "time", 3600, 1), ("hr", "time", 3600, 1), ("h", "time", 3600, 1), ("minutes", "time", 60, 1), ("minute", "time", 60, 1), ("mins", "time", 60, 1), ("min", "time", 60, 1), ("seconds", "time", 1, 1), ("second", "time", 1, 1), ("sec", "time", 1, 1), ("ms", "time", 1, 1000), ("s", "time", 1, 1), ("days", "time", 86400, 1), ("day", "time", 86400, 1), ("weeks", "time", 604_800, 1), ("week", "time", 604_800, 1), ("years", "time", 31_557_600, 1), ("year", "time", 31_557_600, 1),
    ("°c", "temp", 1, 1), ("° c", "temp", 1, 1), ("°k", "kelvin", 1, 1), ("kelvin", "kelvin", 1, 1), ("k", "kelvin", 1, 1), ("°f", "fahr", 1, 1), ("° f", "fahr", 1, 1), ("celsius", "temp", 1, 1), ("fahrenheit", "fahr", 1, 1), ("°", "angle", 1, 1),
    ("gb", "data", 1_000_000_000, 1), ("mb", "data", 1_000_000, 1), ("kb", "data", 1000, 1), ("tb", "data", 1_000_000_000_000, 1), ("bytes", "data", 1, 1), ("bits", "data", 1, 8),
];
const BASE: &[(&str, &str)] = &[
    ("speed", "m/s"), ("acc", "m/s²"), ("density", "kg/m³"), ("heatcap", "J/kg°C"), ("latent", "J/kg"), ("spring", "N/m"), ("torque", "N m"), ("energy", "J"), ("power", "W"), ("force", "N"), ("pressure", "Pa"), ("volt", "V"), ("amp", "A"), ("ohm", "Ω"),
    ("charge", "C"), ("farad", "F"), ("tesla", "T"), ("freq", "Hz"), ("mole", "mol"), ("area", "m²"), ("volume", "m³"), ("length", "m"), ("mass", "kg"), ("time", "s"), ("temp", "°C"), ("kelvin", "K"), ("angle", "°"), ("momentum", "kg m/s"), ("none", ""), ("money", ""), ("percent", "%"), ("years", "years"), ("dioptre", "D"),
];
fn base(d: &str) -> &'static str {
    BASE.iter().find(|b| b.0 == d).map_or("", |b| b.1)
}

#[derive(Clone, Debug)]
struct Qty {
    val: Rat,
    /// In base units.
    si: Rat,
    dim: &'static str,
    unit: String,
    before: String,
    symbol: Option<char>,
}
/// Every number in the text with its unit and the words leading up to it.
fn quantities(text: &str) -> Vec<Qty> {
    let t = tidy(text).replace("ohm's", "ohms").replace("° c", "°c").replace(" degrees celsius", "°c").replace(" degrees c", "°c").replace(" degree celsius", "°c").replace(" degrees", "°");
    let low = t.to_lowercase();
    let c: Vec<char> = low.chars().collect();
    let orig: Vec<char> = if t.chars().count() == c.len() { t.chars().collect() } else { c.clone() };
    let (mut i, mut last, mut out) = (0, 0, vec![]);
    while i < c.len() {
        if !c[i].is_ascii_digit() || i > 0 && c[i - 1].is_alphanumeric() {
            i += 1;
            continue;
        }
        let a = i;
        while i < c.len() && (c[i].is_ascii_digit() || c[i] == '.' && c.get(i + 1).is_some_and(char::is_ascii_digit)) {
            i += 1;
        }
        let Some(mut v) = Rat::parse(&c[a..i].iter().collect::<String>()) else { continue };
        if a > 0 && c[a - 1] == '-' && (a < 2 || !c[a - 2].is_alphanumeric()) {
            v = -v;
        }
        // 3 * 10^8 and 3e8
        let rest: String = c[i..].iter().collect();
        let r2 = rest.trim_start();
        for lead in ["* 10^", "*10^", "x 10^", "x10^"] {
            if let Some(p) = r2.strip_prefix(lead) {
                let k: String = p.chars().enumerate().take_while(|(j, c)| c.is_ascii_digit() || *j == 0 && *c == '-').map(|x| x.1).collect();
                if let Ok(k) = k.parse::<i128>() {
                    if k.abs() <= 30 {
                        v = v * int(10).powi(k);
                        i += rest.len() - r2.len() + lead.len() + k.to_string().len();
                    }
                }
            }
        }
        let rest: String = c[i..].iter().collect();
        let tail = rest.trim_start_matches([' ', '-']);
        let hit = UNITS.iter().filter(|u| tail.starts_with(u.0) && !tail[u.0.len()..].starts_with(|c: char| c.is_alphanumeric() || c == '^' || c == '/')).max_by_key(|u| u.0.len());
        // "5 a day": a bare letter after a space is only a unit when it was written like one
        let hit = hit.filter(|u| {
            let at = i + rest.chars().count() - tail.chars().count();
            !(u.0 == "a" || u.0 == "c" || u.0 == "t" || u.0 == "n" || u.0 == "w" || u.0 == "v" || u.0 == "j" || u.0 == "k") || orig.get(at).is_some_and(|c| c.is_uppercase())
        });
        let mut before: String = c[last..a].iter().collect();
        let sym = {
            let b = before.trim_end().trim_end_matches('-').trim_end();
            b.strip_suffix('=').map(|b| b.trim_end()).and_then(|b| {
                let s = b.chars().last()?;
                let p = b.chars().rev().nth(1);
                (s.is_alphabetic() && !p.is_some_and(char::is_alphabetic)).then(|| orig[..a].iter().rev().skip_while(|c| **c == '-' || c.is_whitespace() || **c == '=').copied().next()).flatten()
            })
        };
        let (dim, f, unit) = match hit {
            Some(u) => {
                let at = i + rest.chars().count() - tail.chars().count();
                i = at + u.0.chars().count();
                (u.1, r(u.2, u.3), pretty_unit(u.0, u.1))
            }
            None if tail.starts_with('%') => ("percent", int(1), "%".to_string()),
            None => ("none", int(1), String::new()),
        };
        if before.len() > 90 {
            before = before.chars().rev().take(80).collect::<Vec<_>>().into_iter().rev().collect();
        }
        let si = if dim == "fahr" { (v - int(32)) * r(5, 9) } else { v * f };
        out.push(Qty { val: v, si, dim: if dim == "fahr" { "temp" } else { dim }, unit, before, symbol: sym });
        last = i;
    }
    out
}
fn pretty_unit(u: &str, dim: &str) -> String {
    match u {
        "n" | "j" | "w" | "v" | "a" | "c" | "t" | "k" | "pa" | "hz" => base(dim).to_string(),
        "kn" => "kN".into(), "kj" => "kJ".into(), "mj" => "MJ".into(), "kw" => "kW".into(), "mw" => "MW".into(), "kv" => "kV".into(), "ma" => "mA".into(), "mv" => "mV".into(), "kpa" => "kPa".into(), "khz" => "kHz".into(), "mhz" => "MHz".into(), "kwh" => "kWh".into(), "kω" => "kΩ".into(), "ω" => "Ω".into(), "l" => "L".into(), "ml" => "mL".into(), "°c" | "° c" => "°C".into(), "μf" | "µf" => "µF".into(), "μc" | "µc" => "µC".into(),
        u if u.starts_with("j/") => base(dim).into(),
        u => u.replace("^2", "²").replace("^3", "³").replace("^-1", "⁻¹").replace("^-2", "⁻²").replace("m3", "m³").replace("m2", "m²").replace("s2", "s²"),
    }
}

pub fn is_unit(s: &str) -> bool {
    UNITS.iter().any(|u| u.0 == s)
}
/// The amounts of time in a question, with their units.
pub fn times(l: &str) -> Vec<(Rat, &'static str)> {
    quantities(l).into_iter().filter(|q| q.dim == "time").filter_map(|q| UNITS.iter().find(|u| u.0 == q.unit).map(|u| (q.val, if u.0.ends_with('s') && u.0.len() > 2 { u.0 } else { UNITS.iter().find(|w| w.0 == format!("{}s", u.0)).map_or(u.0, |w| w.0) }))).collect()
}

pub fn convert(l: &str) -> Option<Solved> {
    let asks = l.contains("convert") || l.contains("how many") && (l.contains(" in ") || l.contains(" are ")) || l.contains(" to ") && l.split_whitespace().count() <= 8 || l.contains(" in ") && l.split_whitespace().count() <= 7;
    if !asks || l.contains('=') {
        return None;
    }
    let unit = |s: &str| {
        let s = s.trim().trim_start_matches("a ").trim_matches(|c: char| "?. ".contains(c));
        match s { "f" => return UNITS.iter().find(|u| u.0 == "°f"), "c" => return UNITS.iter().find(|u| u.0 == "°c"), _ => {} }
        UNITS.iter().find(|u| u.0 == s).or_else(|| UNITS.iter().find(|u| s.starts_with(&format!("{} ", u.0)) && u.0.len() > 1))
    };
    let q = |s: &str| {
        let v = *numbers(s).first()?;
        let i = s.rfind(|c: char| c.is_ascii_digit())?;
        Some((v, unit(&s[i + 1..])?))
    };
    let clean = l.trim().trim_start_matches("convert").trim_start_matches(" what is").trim();
    let mut found = None;
    for sep in [" to ", " into ", " in "] {
        if let Some((a, b)) = clean.split_once(sep) {
            if let (Some(x), Some(u)) = (q(a), unit(b)) {
                found = Some((x.0, x.1, u));
                break;
            }
            // "how many cm in 2 m"
            if let (Some(x), Some(u)) = (q(b).or_else(|| unit(b).map(|u| (int(1), u))), unit(a.trim_start_matches("how many ").trim_end_matches(" are").trim_end_matches(" there"))) {
                if a.contains("how many") {
                    found = Some((x.0, x.1, u));
                    break;
                }
            }
        }
    }
    let (v, a, b) = found?;
    let name = |u: &(&str, &str, i128, i128)| pretty_unit(u.0, u.1);
    let t = |d: &str| ["temp", "fahr", "kelvin"].contains(&d);
    if t(a.1) && t(b.1) {
        let c = match a.1 { "fahr" => (v - int(32)) * r(5, 9), "kelvin" => v - r(27315, 100), _ => v };
        let x = match b.1 { "fahr" => c * r(9, 5) + int(32), "kelvin" => c + r(27315, 100), _ => c };
        let u = |d: &str| match d { "fahr" => "°F", "kelvin" => "K", _ => "°C" };
        let how = match (a.1, b.1) { ("fahr", "temp") => format!("({} − 32) × 5/9", num(v.f())), ("temp", "fahr") => format!("{} × 9/5 + 32", num(v.f())), ("temp", _) => format!("{} + 273.15", num(v.f())), ("kelvin", "temp") => format!("{} − 273.15", num(v.f())), _ => "go through °C first".into() };
        return done("Units", format!("{} {} to {}", num(v.f()), u(a.1), u(b.1)), vec![st("Use the temperature rule.", format!("{how} = {}", num(x.f())))], format!("{} {}", num(x.f()), u(b.1)), "Water freezes at 0 °C = 32 °F and boils at 100 °C = 212 °F.");
    }
    if a.1 != b.1 {
        return None;
    }
    let k = r(a.2, a.3) / r(b.2, b.3);
    let x = v * k;
    let step = if k >= int(1) { st(format!("1 {} is {} {}, so multiply.", name(a), num(k.f()), name(b)), format!("{} × {} = {}", num(v.f()), num(k.f()), num(x.f()))) } else { st(format!("1 {} is {} {}, so divide.", name(b), num(1.0 / k.f()), name(a)), format!("{} ÷ {} = {}", num(v.f()), num(1.0 / k.f()), num(x.f()))) };
    done("Units", format!("{} {} in {}", num(v.f()), name(a), name(b)), vec![step], format!("{} {}", num(x.f()), name(b)), "Going to a smaller unit? Multiply. Going to a bigger unit? Divide.")
}

// ---------- formulas ----------

/// letter, what it is called (first name is shown), what it measures, a fixed value if it has one
type Var = (char, &'static str, &'static str, &'static str);
struct Form {
    topic: &'static str,
    /// for the engine
    eq: &'static str,
    /// for people
    look: &'static str,
    /// one of these must be in the question; empty means the units decide
    need: &'static str,
    vars: &'static [Var],
    tip: &'static str,
}
const G: Var = ('g', "gravity", "acc", "9.8");
const F: &[Form] = &[
    // motion
    Form { topic: "Physics: motion", eq: "v = d/t", look: "speed = distance ÷ time", need: "", vars: &[('v', "speed|velocity|how fast|rate", "speed", ""), ('d', "distance|how far|travel|cover|length", "length", ""), ('t', "time|how long|hours|minutes", "time", "")], tip: "Cover the one you want in the triangle: distance on top, speed and time below." },
    Form { topic: "Physics: motion", eq: "v = u + a*t", look: "v = u + at", need: "", vars: &[('v', "final velocity|final speed|velocity|speed|how fast", "speed", ""), ('u', "initial velocity|initial speed|starting speed|starting velocity", "speed", ""), ('a', "acceleration|deceleration|retardation|accelerate", "acc", ""), ('t', "time|how long", "time", "")], tip: "New speed = old speed + (speed gained each second × seconds)." },
    Form { topic: "Physics: motion", eq: "s = u*t + a*t^2/2", look: "s = ut + ½at²", need: "", vars: &[('s', "distance|displacement|how far|height|how high|depth|travel", "length", ""), ('u', "initial velocity|initial speed|starting speed", "speed", ""), ('a', "acceleration", "acc", ""), ('t', "time|how long", "time", "")], tip: "Use this one when the final speed isn't mentioned." },
    Form { topic: "Physics: motion", eq: "v^2 = u^2 + 2*a*s", look: "v² = u² + 2as", need: "", vars: &[('v', "final velocity|final speed|velocity|speed|how fast", "speed", ""), ('u', "initial velocity|initial speed|starting speed", "speed", ""), ('a', "acceleration|deceleration|retardation", "acc", ""), ('s', "distance|displacement|how far|height|how high|depth", "length", "")], tip: "Use this one when time isn't mentioned." },
    // forces
    Form { topic: "Physics: forces", eq: "F = m*a", look: "F = m × a", need: "", vars: &[('F', "force|push|pull", "force", ""), ('m', "mass|how heavy", "mass", ""), ('a', "acceleration|accelerate", "acc", "")], tip: "Heavier things need a bigger push." },
    Form { topic: "Physics: forces", eq: "W = m*g", look: "W = m × g", need: "weight|weigh", vars: &[('W', "weight|weigh|force", "force", ""), ('m', "mass", "mass", ""), G], tip: "Weight is gravity pulling on mass. On Earth multiply by 9.8." },
    Form { topic: "Physics: forces", eq: "p = m*v", look: "p = m × v", need: "momentum", vars: &[('p', "momentum", "momentum", ""), ('m', "mass", "mass", ""), ('v', "velocity|speed", "speed", "")], tip: "Momentum is mass in motion." },
    Form { topic: "Physics: forces", eq: "J = F*t", look: "impulse = F × t", need: "impulse", vars: &[('J', "impulse", "momentum", ""), ('F', "force", "force", ""), ('t', "time", "time", "")], tip: "A small force for a long time can equal a big force for a short time." },
    Form { topic: "Physics: forces", eq: "F = k*x", look: "F = k × x", need: "", vars: &[('F', "force|load|weight", "force", ""), ('k', "spring constant|stiffness|force constant", "spring", ""), ('x', "extension|stretch|compress|displacement", "length", "")], tip: "Pull twice as hard, the spring stretches twice as far." },
    Form { topic: "Physics: forces", eq: "f = u*N", look: "friction = μ × N", need: "friction", vars: &[('f', "friction|frictional force", "force", ""), ('u', "coefficient", "none", ""), ('N', "normal|reaction", "force", "")], tip: "Rougher or heavier means more friction." },
    Form { topic: "Physics: forces", eq: "F = m*v^2/r", look: "F = mv² ÷ r", need: "circle|circular|centripetal|curve|round", vars: &[('F', "force|centripetal force|tension", "force", ""), ('m', "mass", "mass", ""), ('v', "speed|velocity", "speed", ""), ('r', "radius", "length", "")], tip: "Going round fast in a tight circle needs a big pull to the middle." },
    Form { topic: "Physics: forces", eq: "a = v^2/r", look: "a = v² ÷ r", need: "circle|circular|centripetal", vars: &[('a', "acceleration|centripetal acceleration", "acc", ""), ('v', "speed|velocity", "speed", ""), ('r', "radius", "length", "")], tip: "Turning is accelerating, even at a steady speed." },
    Form { topic: "Physics: forces", eq: "M = F*d", look: "moment = F × d", need: "moment|torque|turning effect", vars: &[('M', "moment|torque|turning effect", "torque", ""), ('F', "force", "force", ""), ('d', "distance|length", "length", "")], tip: "A longer spanner makes turning easier." },
    Form { topic: "Physics: forces", eq: "F = 6.674*10^(-11)*m*n/r^2", look: "F = G m₁m₂ ÷ r²", need: "gravitational force|gravitational attraction|gravitation", vars: &[('F', "force|attraction", "force", ""), ('m', "mass", "mass", ""), ('n', "second mass", "mass", ""), ('r', "distance|apart|separation", "length", "")], tip: "Twice as far away, a quarter of the pull." },
    // energy
    Form { topic: "Physics: energy", eq: "W = F*d", look: "W = F × d", need: "work", vars: &[('W', "work", "energy", ""), ('F', "force|push|pull", "force", ""), ('d', "distance|displacement|how far|height", "length", "")], tip: "No movement, no work, even if you are tired." },
    Form { topic: "Physics: energy", eq: "K = m*v^2/2", look: "KE = ½mv²", need: "kinetic", vars: &[('K', "kinetic energy|kinetic|energy", "energy", ""), ('m', "mass", "mass", ""), ('v', "speed|velocity|how fast", "speed", "")], tip: "Double the speed gives four times the energy." },
    Form { topic: "Physics: energy", eq: "E = m*g*h", look: "PE = mgh", need: "potential|lift|raise|height|stored", vars: &[('E', "potential energy|energy|work|potential", "energy", ""), ('m', "mass", "mass", ""), G, ('h', "height|how high", "length", "")], tip: "Higher and heavier means more stored energy." },
    Form { topic: "Physics: energy", eq: "E = k*x^2/2", look: "E = ½kx²", need: "spring|elastic", vars: &[('E', "energy|elastic energy", "energy", ""), ('k', "spring constant|stiffness", "spring", ""), ('x', "extension|stretch|compress", "length", "")], tip: "Stretch it twice as far, store four times the energy." },
    Form { topic: "Physics: energy", eq: "P = W/t", look: "P = work ÷ time", need: "", vars: &[('P', "power", "power", ""), ('W', "work|energy|heat", "energy", ""), ('t', "time|how long", "time", "")], tip: "Power is how quickly the work gets done." },
    Form { topic: "Physics: energy", eq: "P = F*v", look: "P = F × v", need: "power", vars: &[('P', "power", "power", ""), ('F', "force", "force", ""), ('v', "speed|velocity", "speed", "")], tip: "Same power: push hard slowly, or gently fast." },
    Form { topic: "Physics: energy", eq: "E = m*c^2", look: "E = mc²", need: "mass-energy|rest energy|e=mc|converted to energy|converted into energy|mass energy", vars: &[('E', "energy", "energy", ""), ('m', "mass", "mass", ""), ('c', "speed of light", "speed", "300000000")], tip: "A tiny bit of mass is a huge amount of energy." },
    // heat and matter
    Form { topic: "Physics: heat", eq: "Q = m*c*T", look: "Q = m × c × ΔT", need: "", vars: &[('Q', "heat|energy", "energy", ""), ('m', "mass", "mass", ""), ('c', "specific heat|heat capacity", "heatcap", ""), ('T', "temperature|rise|change|warmer|hotter", "temp", "")], tip: "More stuff, or more degrees, needs more heat." },
    Form { topic: "Physics: heat", eq: "Q = m*L", look: "Q = m × L", need: "latent|melt|boil|evaporat|fusion|vaporis", vars: &[('Q', "heat|energy", "energy", ""), ('m', "mass", "mass", ""), ('L', "latent heat", "latent", "")], tip: "While ice melts, the temperature stays still." },
    Form { topic: "Physics: matter", eq: "D = m/V", look: "density = mass ÷ volume", need: "", vars: &[('D', "density", "density", ""), ('m', "mass", "mass", ""), ('V', "volume", "volume", "")], tip: "Density tells how tightly the stuff is packed." },
    Form { topic: "Physics: matter", eq: "P = F/A", look: "pressure = force ÷ area", need: "", vars: &[('P', "pressure", "pressure", ""), ('F', "force|weight", "force", ""), ('A', "area", "area", "")], tip: "A sharp heel presses harder than a flat shoe." },
    Form { topic: "Physics: matter", eq: "P = h*D*g", look: "P = hρg", need: "pressure|liquid|water|depth|deep|fluid", vars: &[('P', "pressure", "pressure", ""), ('h', "depth|height|deep", "length", ""), ('D', "density", "density", ""), G], tip: "Deeper water presses harder." },
    Form { topic: "Physics: gases", eq: "P*V = n*8.314*T", look: "PV = nRT", need: "gas", vars: &[('P', "pressure", "pressure", ""), ('V', "volume", "volume", ""), ('n', "moles|how many moles", "mole", ""), ('T', "temperature", "kelvin", "")], tip: "Always use kelvin for gases: °C + 273." },
    // electricity
    Form { topic: "Physics: electricity", eq: "V = I*R", look: "V = I × R", need: "", vars: &[('V', "voltage|potential difference|volts|emf", "volt", ""), ('I', "current", "amp", ""), ('R', "resistance", "ohm", "")], tip: "Voltage pushes, resistance slows, current flows." },
    Form { topic: "Physics: electricity", eq: "P = V*I", look: "P = V × I", need: "", vars: &[('P', "power", "power", ""), ('V', "voltage|potential difference", "volt", ""), ('I', "current", "amp", "")], tip: "Watts = volts × amps." },
    Form { topic: "Physics: electricity", eq: "P = I^2*R", look: "P = I²R", need: "power|heat", vars: &[('P', "power", "power", ""), ('I', "current", "amp", ""), ('R', "resistance", "ohm", "")], tip: "Twice the current makes four times the heat." },
    Form { topic: "Physics: electricity", eq: "P = V^2/R", look: "P = V² ÷ R", need: "power|resistance", vars: &[('P', "power", "power", ""), ('V', "voltage|potential difference", "volt", ""), ('R', "resistance", "ohm", "")], tip: "Watts = volts squared ÷ ohms." },
    Form { topic: "Physics: electricity", eq: "Q = I*t", look: "Q = I × t", need: "", vars: &[('Q', "charge", "charge", ""), ('I', "current", "amp", ""), ('t', "time|how long", "time", "")], tip: "Current is charge passing every second." },
    Form { topic: "Physics: electricity", eq: "Q = C*V", look: "Q = C × V", need: "", vars: &[('Q', "charge", "charge", ""), ('C', "capacitance", "farad", ""), ('V', "voltage|potential difference", "volt", "")], tip: "A capacitor is a tiny bucket for charge." },
    Form { topic: "Physics: electricity", eq: "F = 8.9875*10^9*p*q/r^2", look: "F = k q₁q₂ ÷ r²", need: "charge", vars: &[('F', "force", "force", ""), ('p', "charge", "charge", ""), ('q', "second charge", "charge", ""), ('r', "distance|apart|separation", "length", "")], tip: "Same signs push apart, opposite signs pull together." },
    Form { topic: "Physics: electricity", eq: "F = B*I*L", look: "F = B × I × L", need: "magnetic", vars: &[('F', "force", "force", ""), ('B', "magnetic field|field", "tesla", ""), ('I', "current", "amp", ""), ('L', "length", "length", "")], tip: "This push is what turns electric motors." },
    // waves
    Form { topic: "Physics: waves", eq: "v = f*w", look: "v = f × λ", need: "", vars: &[('v', "speed|velocity", "speed", ""), ('f', "frequency", "freq", ""), ('w', "wavelength", "length", "")], tip: "Speed = waves each second × length of a wave." },
    Form { topic: "Physics: waves", eq: "T = 1/f", look: "T = 1 ÷ f", need: "period|frequency", vars: &[('T', "period|time period|time", "time", ""), ('f', "frequency", "freq", "")], tip: "Fast wiggles have a short period." },
    Form { topic: "Physics: waves", eq: "T = 2*pi*sqrt(L/g)", look: "T = 2π√(L/g)", need: "pendulum", vars: &[('T', "period|time", "time", ""), ('L', "length", "length", ""), G], tip: "A longer pendulum swings slower. Its weight doesn't matter." },
    Form { topic: "Physics: waves", eq: "E = 6.626*10^(-34)*f", look: "E = h × f", need: "photon|planck", vars: &[('E', "energy", "energy", ""), ('f', "frequency", "freq", "")], tip: "Bluer light carries more energy." },
    Form { topic: "Physics: light", eq: "1/f = 1/v + 1/u", look: "1/f = 1/v + 1/u", need: "lens|mirror", vars: &[('f', "focal length|focal", "length", ""), ('v', "image distance|image", "length", ""), ('u', "object distance|object", "length", "")], tip: "Real images have a positive distance here." },
    // shapes
    Form { topic: "Geometry", eq: "A = l*w", look: "area = length × width", need: "rectangle|rectangular|room|garden|field", vars: &[('A', "area", "area", ""), ('l', "length|long", "length", ""), ('w', "width|breadth|wide", "length", "")], tip: "Area counts the squares inside." },
    Form { topic: "Geometry", eq: "P = 2*(l + w)", look: "perimeter = 2 × (length + width)", need: "rectangle|rectangular|room|garden|field", vars: &[('P', "perimeter|fence|fencing|border", "length", ""), ('l', "length|long", "length", ""), ('w', "width|breadth|wide", "length", "")], tip: "Perimeter is the walk around the edge." },
    Form { topic: "Geometry", eq: "A = a^2", look: "area = side²", need: "square", vars: &[('A', "area", "area", ""), ('a', "side", "length", "")], tip: "Side times itself." },
    Form { topic: "Geometry", eq: "P = 4*a", look: "perimeter = 4 × side", need: "square", vars: &[('P', "perimeter", "length", ""), ('a', "side", "length", "")], tip: "Four equal sides." },
    Form { topic: "Geometry", eq: "A = b*h/2", look: "area = ½ × base × height", need: "triangle|triangular", vars: &[('A', "area", "area", ""), ('b', "base", "length", ""), ('h', "height|altitude", "length", "")], tip: "A triangle is half a rectangle." },
    Form { topic: "Geometry", eq: "A = b*h", look: "area = base × height", need: "parallelogram", vars: &[('A', "area", "area", ""), ('b', "base", "length", ""), ('h', "height", "length", "")], tip: "Push it straight and it is a rectangle." },
    Form { topic: "Geometry", eq: "A = (a + b)*h/2", look: "area = ½(a + b) × h", need: "trapezium|trapezoid", vars: &[('A', "area", "area", ""), ('a', "parallel sides|sides|bases", "length", ""), ('b', "second side", "length", ""), ('h', "height|distance between", "length", "")], tip: "Average the two parallel sides, then times the height." },
    Form { topic: "Geometry", eq: "A = pi*r^2", look: "area = πr²", need: "circle|circular", vars: &[('A', "area", "area", ""), ('r', "radius", "length", "")], tip: "Pi r squared. (No, pies are round.)" },
    Form { topic: "Geometry", eq: "C = 2*pi*r", look: "circumference = 2πr", need: "circle|circular|wheel", vars: &[('C', "circumference|perimeter|around", "length", ""), ('r', "radius", "length", "")], tip: "A bit more than 3 times the distance across." },
    Form { topic: "Geometry", eq: "A = pi*d^2/4", look: "area = πd² ÷ 4", need: "circle|circular", vars: &[('A', "area", "area", ""), ('d', "diameter", "length", "")], tip: "Halve the diameter to get the radius, then πr²." },
    Form { topic: "Geometry", eq: "C = pi*d", look: "circumference = π × d", need: "circle|circular|wheel", vars: &[('C', "circumference|perimeter|around", "length", ""), ('d', "diameter", "length", "")], tip: "A bit more than 3 times the distance across." },
    Form { topic: "Geometry", eq: "c^2 = a^2 + b^2", look: "c² = a² + b²", need: "right triangle|right-angled|right angled|hypotenuse|pythag", vars: &[('c', "hypotenuse|longest side", "length", ""), ('a', "legs|sides|leg|side|base", "length", ""), ('b', "other side|third side|second leg|other leg|height|how high", "length", "")], tip: "Square the two short sides, add, then square root." },
    Form { topic: "Geometry", eq: "V = l*w*h", look: "volume = length × width × height", need: "box|cuboid|tank|rectangular prism|room", vars: &[('V', "volume|capacity|hold", "volume", ""), ('l', "length|long", "length", ""), ('w', "width|breadth|wide", "length", ""), ('h', "height|high|deep|depth|tall", "length", "")], tip: "Volume counts the little cubes inside." },
    Form { topic: "Geometry", eq: "S = 2*(l*w + w*h + h*l)", look: "surface = 2(lw + wh + hl)", need: "box|cuboid|rectangular prism", vars: &[('S', "surface area|surface", "area", ""), ('l', "length", "length", ""), ('w', "width|breadth", "length", ""), ('h', "height", "length", "")], tip: "Six faces in three matching pairs." },
    Form { topic: "Geometry", eq: "V = a^3", look: "volume = side³", need: "cube", vars: &[('V', "volume", "volume", ""), ('a', "side|edge", "length", "")], tip: "Side × side × side." },
    Form { topic: "Geometry", eq: "S = 6*a^2", look: "surface = 6 × side²", need: "cube", vars: &[('S', "surface area|surface", "area", ""), ('a', "side|edge", "length", "")], tip: "A cube has six equal faces." },
    Form { topic: "Geometry", eq: "V = pi*r^2*h", look: "volume = πr²h", need: "cylinder|cylindrical", vars: &[('V', "volume|capacity", "volume", ""), ('r', "radius", "length", ""), ('h', "height|length|deep|tall", "length", "")], tip: "Circle area times height." },
    Form { topic: "Geometry", eq: "S = 2*pi*r*(r + h)", look: "surface = 2πr(r + h)", need: "cylinder", vars: &[('S', "surface area|surface", "area", ""), ('r', "radius", "length", ""), ('h', "height", "length", "")], tip: "Two circles and a rolled-up rectangle." },
    Form { topic: "Geometry", eq: "V = pi*r^2*h/3", look: "volume = ⅓πr²h", need: "cone", vars: &[('V', "volume", "volume", ""), ('r', "radius", "length", ""), ('h', "height", "length", "")], tip: "Three cones fill one cylinder." },
    Form { topic: "Geometry", eq: "V = 4*pi*r^3/3", look: "volume = 4/3 πr³", need: "sphere|ball", vars: &[('V', "volume", "volume", ""), ('r', "radius", "length", "")], tip: "Four thirds pi r cubed." },
    Form { topic: "Geometry", eq: "S = 4*pi*r^2", look: "surface = 4πr²", need: "sphere|ball", vars: &[('S', "surface area|surface", "area", ""), ('r', "radius", "length", "")], tip: "The skin of a ball is exactly four circles." },
    Form { topic: "Geometry", eq: "S = (n - 2)*180", look: "sum of angles = (n − 2) × 180°", need: "sum of the interior|sum of interior|interior angles", vars: &[('S', "sum", "angle", ""), ('n', "sides", "none", "")], tip: "Cut the shape into triangles. Each is worth 180°." },
    // money
    Form { topic: "Money", eq: "I = P*R*T/100", look: "interest = P × R × T ÷ 100", need: "simple interest", vars: &[('I', "simple interest|interest", "money", ""), ('P', "principal|invest|deposit|loan|borrow|on", "money", ""), ('R', "rate|per annum|%", "percent", ""), ('T', "time|years|for", "years", "")], tip: "Simple interest is the same every year." },
    Form { topic: "Money", eq: "A = P*(1 + R/100)^T", look: "amount = P(1 + R/100)ᵀ", need: "compound", vars: &[('A', "amount|total|worth|interest", "money", ""), ('P', "principal|invest|deposit|loan|borrow|on", "money", ""), ('R', "rate|per annum|%", "percent", ""), ('T', "time|years|for", "years", "")], tip: "Compound interest earns interest on the interest." },
];

/// Mirrors and lenses with the signs used in Indian schools: distances against the light are minus.
fn optics(low: &str, qs: &[Qty]) -> Option<Solved> {
    let mirror = low.contains("mirror");
    if mirror == low.contains("lens") || !qs.iter().all(|q| q.dim == "length") || low.contains("refractive") {
        return None;
    }
    let concave = low.contains("concave") || !mirror && low.contains("diverging") || mirror && low.contains("converging");
    let convex = low.contains("convex") || mirror && low.contains("diverging") || !mirror && low.contains("converging");
    if concave == convex {
        return None;
    }
    let unit = &qs.first()?.unit;
    if qs.iter().any(|q| q.unit != *unit) {
        return None;
    }
    let (mut u, mut f, mut size, mut curve) = (None, None, None, None);
    for q in qs {
        let b = q.before.as_str();
        let last = |w: &[&str]| w.iter().filter_map(|w| b.rfind(w)).max();
        let after = |w: &str| low.contains(&format!("{} {} {w}", num(q.val.f()), q.unit)) || low.contains(&format!("{}{} {w}", num(q.val.f()), q.unit));
        let (a, c, d, e) = (last(&["focal length", "focal"]), last(&["object", "placed", "distance", "kept", "stands", "candle", "needle", "pin "]), last(&["height", "size", "tall"]), last(&["radius", "curvature"]));
        let slot = if after("tall") || after("high") || after("long") || after("in height") || after("in size") || d.is_some() && d > a && d > c && d > e { &mut size }
            else if e.is_some() && e > a && e > c && e > d || after("radius") { &mut curve }
            else if a.is_some() && a > c || after("focal") { &mut f }
            else if c.is_some() && last(&["image"]).is_none_or(|i| Some(i) < c) { &mut u }
            else { return None };
        if slot.replace(q.val.abs()).is_some() {
            return None;
        }
    }
    if !["image", "magnification"].iter().any(|w| low.contains(w)) || ["image is formed at", "real image is", "virtual image is", "magnification of", "should", "power"].iter().any(|w| low.contains(w)) {
        return None;
    }
    let mut steps = vec![];
    let u = -u?;
    let f = f.or(curve.map(|c| c / int(2)))?;
    if u.n == 0 || f.n == 0 {
        return None;
    }
    let f = if concave { -f } else { f };
    let p = |x: Rat| if x.n < 0 { format!("({})", num(x.f())) } else { num(x.f()) };
    let known = st("Write down what we know.", format!("u = {} {unit}\nf = {} {unit}", num(u.f()), num(f.f())));
    let sign = if f.n < 0 { "f = −, u = −" } else { "f = +, u = −" };
    let mut side = vec![sign.to_string()];
    if let Some(c) = curve {
        side.insert(0, format!("f = R/2 = {}/2 = {}", num(c.f()), num((c / int(2)).f())));
    }
    steps.push(crate::twelve::aside(known, &side));
    steps.push(st(if mirror { "Write the mirror formula." } else { "Write the lens formula." }, if mirror { "1/v + 1/u = 1/f" } else { "1/v − 1/u = 1/f" }));
    steps.push(st("Put the numbers in.", format!("1/v {} 1/{} = 1/{}", if mirror { '+' } else { '−' }, p(u), p(f))));
    // 1/v alone
    let part = |x: Rat| if x.n < 0 { format!("−1/{}", num(-x.f())) } else { format!("1/{}", num(x.f())) };
    let ou = if mirror { -u } else { u };
    let two = format!("1/v = {} {} 1/{}", part(f), if ou.n < 0 { '−' } else { '+' }, num(ou.f().abs()));
    steps.push(st("Keep 1/v alone.", two));
    let one = int(1) / f + int(1) / ou;
    let whole = f.d == 1 && u.d == 1;
    let place = if mirror { "mirror" } else { "lens" };
    if one.n == 0 {
        steps.push(st("Subtract.", "1/v = 0"));
        return done("Physics: light", "Find the image distance", steps, "the image is at infinity", "Object at the focus: the rays leave parallel.");
    }
    let v = int(1) / one;
    let sum = st("Take the LCM and add.", format!("1/v = {}{}/{}", if one.n < 0 { "−" } else { "" }, one.n.abs(), one.d));
    steps.push(if whole {
        let (a, b) = (f.n.abs(), ou.n.abs());
        let mut g = (a, b);
        while g.1 != 0 { g = (g.1, g.0 % g.1) }
        let l = a / g.0 * b;
        let (x, y) = (l / f.n, l / ou.n);
        let mut w = vec![format!("LCM = {l}"), format!("{l} ÷ {a} = {}", l / a), format!("{l} ÷ {b} = {}", l / b), format!("{} {} {} = {}", num(x as f64), if y < 0 { '−' } else { '+' }, y.abs(), num((x + y) as f64))];
        if one.d != l {
            w.push(format!("{}/{l} = {}{}/{}", num((x + y) as f64), if one.n < 0 { "−" } else { "" }, one.n.abs(), one.d));
        }
        crate::twelve::aside(sum, &w)
    } else { sum });
    steps.push(st("Turn it over.", format!("v = {} {unit}", num(v.f()))));
    let m = if mirror { -(v / u) } else { v / u };
    steps.push(st("Now the magnification.", if mirror { "m = −v/u" } else { "m = v/u" }));
    steps.push(st("Put the numbers in.", format!("m = {}{}/{} = {}", if mirror { "−" } else { "" }, p(v), p(u), num(m.f()))));
    let real = m.n < 0;
    let dim = m.f().abs();
    let nature = format!("{}, {}", if real { "real and inverted" } else { "virtual and upright" }, if (dim - 1.0).abs() < 1e-9 { "same size" } else if dim > 1.0 { "bigger" } else { "smaller" });
    let mut answer = format!("v = {} {unit}, {nature}", num(v.f()));
    if let Some(h) = size {
        steps.push(st("Image height = m × object height.", format!("{} × {} = {} {unit}", num(m.f()), num(h.f()), num((m * h).f()))));
        answer += &format!(", image height {} {unit}", num((m * h).f().abs()));
    }
    let side = match (mirror, v.n < 0) { (true, true) => "in front of the mirror", (true, false) => "behind the mirror", (false, true) => "on the same side as the object", _ => "on the other side of the lens" };
    answer += &format!(" ({} {unit} {side})", num(v.f().abs()));
    let _ = place;
    done("Physics: light", "Find the image distance", steps, answer, "Distances against the light are minus, distances along it are plus.")
}

/// Resistors that share one connection.
fn resistors(low: &str, qs: &[Qty]) -> Option<Solved> {
    let (s, p) = (low.contains("series"), low.contains("parallel"));
    if s == p || !low.contains("resist") || !["equivalent", "total resistance", "effective", "combined", "resultant", "net resistance", "combination"].iter().any(|w| low.contains(w)) || qs.iter().any(|q| q.dim != "ohm" && q.dim != "none") {
        return None;
    }
    let ohms: Vec<Rat> = qs.iter().filter(|q| q.dim == "ohm").map(|q| q.val).collect();
    if qs.iter().filter(|q| q.dim == "ohm").any(|q| q.unit != "Ω" && !q.unit.starts_with("ohm") && q.unit != "ω") {
        return None;
    }
    let bare: Vec<Rat> = qs.iter().filter(|q| q.dim == "none").map(|q| q.val).collect();
    let word = ["two", "three", "four", "five", "six", "seven", "eight", "nine", "ten"].iter().position(|w| low.contains(&format!(" {w} ")) ).map(|i| i as i128 + 2);
    let r: Vec<Rat> = if low.contains("each") || low.contains("identical") || low.contains("equal resist") {
        let n = match bare[..] { [n] if n.d == 1 => n.n, [] => word?, _ => return None };
        if ohms.len() != 1 || !(2..=10).contains(&n) { return None; }
        vec![ohms[0]; n as usize]
    } else {
        match bare[..] {
            [] => ohms,
            [n, ..] if n == int(ohms.len() as i128) && bare.len() == 1 => ohms,
            _ => qs.iter().map(|q| q.val).collect(),
        }
    };
    if !(2..=10).contains(&r.len()) || r.iter().any(|x| x.n <= 0) || word.is_some_and(|w| w != r.len() as i128) {
        return None;
    }
    let name = |i: usize| format!("R{}", char::from_u32('₁' as u32 + i as u32).unwrap_or(' '));
    let list = |f: &dyn Fn(usize) -> String| (0..r.len().min(9)).map(f).collect::<Vec<_>>();
    let mut steps = vec![st("Write down what we know.", list(&|i| format!("{} = {} Ω", name(i), num(r[i].f()))).join("\n"))];
    if s {
        let t = r.iter().fold(int(0), |a, b| a + *b);
        steps.push(st("In series, resistances simply add.", format!("R = {}", list(&name).join(" + "))));
        steps.push(st("Put the numbers in.", format!("R = {}", r.iter().map(|x| num(x.f())).collect::<Vec<_>>().join(" + "))));
        steps.push(st("Add them.", format!("R = {} Ω", num(t.f()))));
        return done("Physics: electricity", "Find the equivalent resistance", steps, format!("R = {} Ω", num(t.f())), "Series is always more than the biggest one.");
    }
    let one = r.iter().fold(int(0), |a, b| a + int(1) / *b);
    steps.push(st("In parallel, the upside-down values add.", format!("1/R = {}", list(&|i| format!("1/{}", name(i))).join(" + "))));
    steps.push(st("Put the numbers in.", format!("1/R = {}", r.iter().map(|x| format!("1/{}", num(x.f()))).collect::<Vec<_>>().join(" + "))));
    let sum = st("Take the LCM and add.", format!("1/R = {}/{}", one.n, one.d));
    steps.push(if r.iter().all(|x| x.d == 1) {
        let gcd = |mut a: i128, mut b: i128| { while b != 0 { (a, b) = (b, a % b) } a };
        let l = r.iter().fold(1, |a, b| a / gcd(a, b.n) * b.n);
        let mut w = vec![format!("LCM = {l}")];
        w.extend(r.iter().take(4).map(|x| format!("{l} ÷ {} = {}", x.n, l / x.n)));
        let t: i128 = r.iter().map(|x| l / x.n).sum();
        w.push(format!("{} = {t}", r.iter().map(|x| (l / x.n).to_string()).collect::<Vec<_>>().join(" + ")));
        if one.d != l { w.push(format!("{t}/{l} = {}/{}", one.n, one.d)); }
        crate::twelve::aside(sum, &w)
    } else { sum });
    let t = int(1) / one;
    steps.push(st("Turn it over.", format!("R = {} Ω", num(t.f()))));
    done("Physics: electricity", "Find the equivalent resistance", steps, format!("R = {} Ω", num(t.f())), "Parallel is always less than the smallest one.")
}

pub fn formula(q: &str) -> Option<Solved> {
    let mut low = format!(" {} ", tidy(q).to_lowercase().replace('\n', " "));
    if low.split_whitespace().count() < 3 {
        return None;
    }
    for (a, b) in [("rupees", ""), ("dollars", ""), ("$", " "), ("₹", " "), ("€", " "), ("£", " "), (" rs.", " "), (" rs ", " "), (" pkr ", " "), (" inr ", " ")] {
        low = low.replace(a, b);
    }
    let money = low.contains("interest");
    let mut qs = quantities(if money { &low } else { q });
    if money {
        for x in &mut qs {
            if x.unit.starts_with("year") {
                (x.dim, x.si, x.unit) = ("years", x.val, "years".into());
            } else if x.unit.starts_with("month") {
                return None;
            } else if x.dim == "none" {
                x.dim = "money";
            }
        }
    }
    if qs.is_empty() || qs.len() > 6 {
        return None;
    }
    // a temperature change is given by its two ends
    if qs.iter().filter(|x| x.dim == "temp").count() == 2 {
        let i = qs.iter().position(|x| x.dim == "temp")?;
        let j = qs.iter().rposition(|x| x.dim == "temp")?;
        let d = (qs[j].si - qs[i].si).abs();
        qs[i].si = d;
        qs[i].val = d;
        qs.remove(j);
    }
    let mut zeros: Vec<(&str, &str)> = vec![];
    if ["from rest", "at rest", "dropped", "falls from", "is released", "starts from a stop", "free fall", "falls freely"].iter().any(|w| low.contains(w)) && !low.contains("come to rest") && !low.contains("comes to rest") {
        zeros.push(("initial", "u = 0 (starts from rest)"));
    }
    if ["comes to rest", "come to rest", "to a stop", "stops", "to stop", "brought to rest", "maximum height", "highest point"].iter().any(|w| low.contains(w)) {
        zeros.push(("final", "v = 0 (ends at rest)"));
    }
    let falling = ["dropped", "falls", "free fall", "thrown", "fall freely"].iter().any(|w| low.contains(w));
    // the part that asks
    let ask_at = ["find ", "calculate ", "what is ", "what's ", "what was ", "what will ", "determine ", "work out ", "how ", "what ", "compute "].iter().filter_map(|w| low.rfind(&format!(" {w}")).or(low.rfind(&format!(",{w}")))).max().unwrap_or(0);
    let ask = &low[ask_at..];
    if let Some(s) = optics(&low, &qs).or_else(|| resistors(&low, &qs)) {
        return Some(s);
    }
    // these need signs or a circuit, and a plain formula would give a wrong number
    if ["convex mirror", "concave lens", "diverging", "virtual", "behind the mirror"].iter().any(|w| low.contains(w)) || low.contains("resist") && low.contains("parallel") {
        return None;
    }
    if low.contains("thrown") && ["up", "maximum height", "highest"].iter().any(|w| low.contains(w)) {
        for x in &mut qs {
            if x.dim == "acc" && x.si.n > 0 {
                (x.si, x.val) = (-x.si, -x.val);
            }
        }
    }
    let mut best: Option<(i32, Solved)> = None;
    for f in F {
        if !f.need.is_empty() && !f.need.split('|').any(|w| low.contains(w)) {
            continue;
        }
        // the shape has to be the one asked about
        if f.need == "square" && (low.contains("square m") || low.contains("square root") || low.contains("squared")) || f.need == "cube" && low.contains("cube root") {
            continue;
        }
        if let Some((score, s)) = fit(f, &qs, ask, &low, &zeros, falling) {
            if best.as_ref().is_none_or(|b| score > b.0) {
                best = Some((score, s));
            }
        }
    }
    best.map(|b| b.1)
}

fn fit(f: &Form, qs: &[Qty], ask: &str, low: &str, zeros: &[(&str, &str)], falling: bool) -> Option<(i32, Solved)> {
    let geo = f.topic == "Geometry";
    let names = |v: &Var| v.1.split('|').collect::<Vec<_>>();
    // which letter is wanted: the one named first in the asking part
    let mut wanted: Option<(usize, usize, char)> = None;
    for v in f.vars.iter().filter(|v| v.3.is_empty()) {
        for n in names(v) {
            if let Some(i) = ask.find(n) {
                let better = wanted.is_none_or(|w| i < w.0 || i == w.0 && n.len() > w.1);
                if better {
                    wanted = Some((i, n.len(), v.0));
                }
            }
        }
    }
    let mut want = wanted?.2;
    // "find v": a bare letter
    if let Some(v) = f.vars.iter().find(|v| ask.split_whitespace().nth(1).map(|w| w.trim_matches(|c: char| !c.is_alphanumeric())) == Some(&v.0.to_lowercase().to_string())) {
        want = v.0;
    }
    let mut known: Vec<(char, Rat, String)> = vec![];
    let mut lines: Vec<String> = vec![];
    let mut changed: Vec<String> = vec![];
    let units: Vec<&str> = qs.iter().filter(|q| q.dim == "length").map(|q| q.unit.as_str()).collect();
    let one_unit = geo && qs.iter().all(|q| q.dim == "none" || q.dim == "length" || q.dim == "area" || q.dim == "volume") && units.windows(2).all(|w| w[0] == w[1]) && !qs.iter().any(|q| q.dim == "volume" || q.dim == "area" && units.first().is_some_and(|u| q.unit != format!("{u}²")));
    let mut used = vec![false; qs.len()];
    let mut score = 0;
    let mut sums: Vec<String> = vec![];
    // grams and cubic centimetres go together as they are
    let cgs = f.eq == "D = m/V" && want == 'D' && qs.iter().all(|q| q.dim == "mass" && q.unit.starts_with('g') || q.dim == "volume" && q.unit == "cm³");
    let mut put = |v: &Var, q: &Qty, known: &mut Vec<(char, Rat, String)>, lines: &mut Vec<String>, changed: &mut Vec<String>| {
        let raw = one_unit || cgs || q.dim == "none" || q.dim == "money" || q.dim == "years" || q.dim == "percent" || q.dim == "angle";
        let val = if raw { q.val } else { q.si };
        lines.push(format!("{} = {}{}{}", v.0, num(q.val.f()), if q.unit.is_empty() || q.unit == "°" || q.unit == "%" { "" } else { " " }, q.unit));
        if !raw && q.si != q.val {
            changed.push(format!("{} {} = {} {}", num(q.val.f()), q.unit, num(q.si.f()), base(q.dim)));
            if q.unit.starts_with("km/") || q.unit == "kmph" {
                sums.push(format!("1 km/h = 5/18 m/s"));
                sums.push(format!("{} × 5/18 = {}", num(q.val.f()), num(q.si.f())));
            } else if q.val.n != 0 && q.dim != "temp" {
                let k = q.si / q.val;
                if num(k.f().max(1.0 / k.f())).len() < 9 {
                    sums.push(if k.f() >= 1.0 { format!("{} × {} = {}", num(q.val.f()), num(k.f()), num(q.si.f())) } else { format!("{} ÷ {} = {}", num(q.val.f()), num(1.0 / k.f()), num(q.si.f())) });
                }
            }
        }
        known.push((v.0, val, String::new()));
    };
    // a ball that stops at the top: the speed given is the first one, not the last
    let taken = |v: &Var| v.2 == "speed" && zeros.iter().any(|z| v.1.starts_with(z.0));
    let dim_ok = |v: &Var, q: &Qty| !taken(v) && (v.2 == q.dim || q.dim == "none" && (geo || v.2 == "none") || v.2 == "kelvin" && q.dim == "temp" || v.2 == "none" && q.dim == "none");
    // first by symbol or by name just before the number
    for (i, q) in qs.iter().enumerate() {
        let hit = f.vars.iter().find(|v| q.symbol == Some(v.0) && dim_ok(v, q)).or_else(|| {
            let b = &q.before;
            f.vars.iter().filter(|v| dim_ok(v, q) && v.3.is_empty()).filter_map(|v| names(v).iter().filter_map(|n| b.rfind(*n).map(|p| p + n.len())).max().map(|p| (p, v))).max_by_key(|x| x.0).map(|x| x.1)
        });
        if let Some(v) = hit {
            if v.0 != want && !known.iter().any(|k| k.0 == v.0) {
                put(v, q, &mut known, &mut lines, &mut changed);
                used[i] = true;
                score += 3;
            }
        }
    }
    // speeds: "from 10 m/s to 30 m/s"
    // then by what the unit measures, in reading order
    for (i, q) in qs.iter().enumerate() {
        if used[i] {
            continue;
        }
        let mut free: Vec<&Var> = f.vars.iter().filter(|v| v.0 != want && v.3.is_empty() && dim_ok(v, q) && !known.iter().any(|k| k.0 == v.0)).collect();
        if q.dim == "speed" && free.len() == 2 {
            // one of u and v
            let end = ["final", "reach", " to ", "becomes", "increases to", "hits"].iter().any(|w| q.before.rsplit(['.', ',']).next().unwrap_or("").contains(w)) || zeros.iter().any(|z| z.0 == "initial");
            free.retain(|v| (v.0 == 'v') == end);
        }
        let v = free.first()?; // a number this formula has no place for: wrong formula
        put(v, q, &mut known, &mut lines, &mut changed);
        used[i] = true;
        score += 1;
    }
    for v in f.vars {
        if v.0 == want || known.iter().any(|k| k.0 == v.0) {
            continue;
        }
        if let Some(q) = Rat::parse(v.3) {
            known.push((v.0, q, String::new()));
            lines.push(format!("{} = {} {}", v.0, num(q.f()), base(v.2)));
            score -= 1;
        } else if let Some(z) = zeros.iter().find(|z| v.1.starts_with(z.0)) {
            known.push((v.0, int(0), String::new()));
            lines.push(z.1.to_string());
        } else if v.2 == "acc" && falling {
            let up = low.contains("thrown up") || low.contains("thrown vertically up") || low.contains("maximum height") || low.contains("upward");
            known.push((v.0, r(if up { -98 } else { 98 }, 10), String::new()));
            lines.push(format!("{} = {}9.8 m/s² (gravity)", v.0, if up { "−" } else { "" }));
        } else {
            return None;
        }
    }
    if used.iter().any(|u| !u) {
        return None;
    }
    if !f.need.is_empty() {
        score += 2;
    }
    let (a, b) = f.eq.split_once('=')?;
    let (mut a, mut b) = (read(a)?.e(), read(b)?.e());
    let mut kelvin = None;
    for (c, val, _) in &known {
        let mut val = *val;
        if f.vars.iter().any(|v| v.0 == *c && v.2 == "kelvin") && qs.iter().any(|q| q.dim == "temp") {
            val = val + int(273);
            kelvin = Some(format!("{} °C = {} K", num(val.f() - 273.0), num(val.f())));
        }
        a = a.sub(*c, &E::N(val));
        b = b.sub(*c, &E::N(val));
    }
    changed.extend(kelvin);
    let slow = f.vars.iter().find(|v| v.0 == want)?;
    let rr = solve_for(&a, &b, want)?;
    let x = rr.found.iter().filter(|x| x.f().is_finite()).max_by(|x, y| x.f().total_cmp(&y.f()))?.clone();
    let val = x.f();
    if !val.is_finite() || val < 0.0 && slow.2 != "acc" && slow.2 != "speed" && slow.2 != "length" {
        return None;
    }
    let unit = if one_unit {
        let u = units.first().copied().unwrap_or("");
        let u = if u.is_empty() { qs.iter().find(|q| q.dim == "area").map(|q| q.unit.trim_end_matches('²')).unwrap_or("") } else { u };
        if u.is_empty() { if slow.2 == "area" { "square units".into() } else if slow.2 == "volume" { "cubic units".into() } else if slow.2 == "angle" { "°".to_string() } else { "units".into() } } else { format!("{u}{}", match slow.2 { "area" => "²", "volume" => "³", "angle" => "°", _ => "" }) }
    } else if cgs {
        "g/cm³".to_string()
    } else {
        base(slow.2).to_string()
    };
    let gap = if unit == "°" || unit.is_empty() || unit == "%" { "" } else { " " };
    let shown = if matches!(x, E::N(_)) || !geo { format!("{}{gap}{unit}", num(val)) } else { format!("{}{gap}{unit} ≈ {}{gap}{unit}", show(&x), num(val)) };
    let mut steps = vec![st("Write down what we know.", lines.join("\n"))];
    if !changed.is_empty() {
        let x = st("Change to standard units.", changed.join(",  "));
        sums.dedup();
        steps.push(if sums.is_empty() { x } else { crate::twelve::aside(x, &sums) });
    }
    steps.push(st("Choose the formula that has these letters.", f.look.to_string()));
    let line = format!("{} = {}", show(&a), show(&b));
    let last = format!("{want} = {shown}");
    // every number in the place of its letter, in the order of the formula
    let fill = |t: &str| {
        let t = t.trim().replace("sqrt", "√").replace("pi", "π").replace("^2", "²").replace("^3", "³");
        let mut o = String::new();
        for c in t.chars() {
            match known.iter().find(|k| k.0 == c) {
                Some(k) => {
                    let n = num(k.1.f());
                    o += &if n.contains('×') || k.1.n < 0 { format!("({n})") } else { n };
                }
                None => o.push(c),
            }
        }
        if t.starts_with("1/") { o } else { o.replace('*', " × ").replace('/', " ÷ ") }
    };
    let (l0, r0) = f.eq.split_once('=')?;
    if l0.trim() == want.to_string() && !b.has(want) {
        steps.push(st("Put the numbers in.", format!("{want} = {}", fill(r0))));
        steps.push(st(format!("Solve for {}.", slow.1.split('|').next()?), last));
    } else {
        let first = format!("{} = {}", fill(l0), fill(r0));
        steps.push(st("Put the numbers in.", first.clone()));
        let sides = (poly(&a, want), poly(&b, want));
        let linear = match &sides { (Some(p), Some(q)) if p.len() < 3 && q.len() < 3 => Some((p.clone(), q.clone())), _ => None };
        let broken = line.contains('/') || rr.steps.iter().any(|x| x.show.contains('/'));
        if let (true, Some((p, q))) = (broken && !f.eq.starts_with("1/"), linear) {
            // decimals stay decimals: 19.6s, not 98s/5
            let at = |p: &[Rat], i: usize| p.get(i).copied().unwrap_or(int(0));
            let (mut k, mut c) = (at(&p, 1) - at(&q, 1), at(&q, 0) - at(&p, 0));
            if k.n < 0 {
                (k, c) = (-k, -c);
            }
            if k != int(1) {
                steps.push(st(format!("Keep {want} on one side."), format!("{}{want} = {}", num(k.f()), num(c.f()))));
                steps.push(st(format!("Divide both sides by {}.", num(k.f())), format!("{want} = {}", num(val))));
            }
        } else if first != line && !broken {
            steps.push(st("Work out each part.", line.clone()));
        }
        // the letter is brought alone, one move at a time
        if rr.steps.len() < 6 && !line.contains("⁻") && !broken {
            steps.extend(rr.steps.iter().cloned());
        }
        steps.push(st("Write it with its unit.", last));
    }
    let name = slow.1.split('|').next()?;
    let mut answer = format!("{name} = {shown}");
    if cgs {
        answer += &format!(" = {} kg/m³", num(val * 1000.0));
    }
    if !one_unit {
        // a friendlier unit when the base one is awkward
        if slow.2 == "time" && val >= 120.0 && qs.iter().any(|q| q.unit.contains("km") || q.unit.contains('h')) {
            answer += &if val >= 3600.0 { format!(" = {} hours", num(val / 3600.0)) } else { format!(" = {} minutes", num(val / 60.0)) };
        } else if slow.2 == "speed" && qs.iter().any(|q| q.unit == "km" || q.unit == "km/h") {
            answer += &format!(" = {} km/h", num(val * 3.6));
        } else if slow.2 == "length" && val >= 1000.0 {
            answer += &format!(" = {} km", num(val / 1000.0));
        } else if slow.2 == "volume" && f.topic == "Physics: gases" {
            answer += &format!(" = {} litres", num(val * 1000.0));
        }
    }
    if f.topic == "Money" && f.need == "compound" && ask.contains("interest") && !ask.contains("amount") {
        let p = known.iter().find(|k| k.0 == 'P')?.1;
        steps.push(st("Interest is what was added on top.", format!("{} − {} = {}", num(val), num(p.f()), num(val - p.f()))));
        answer = format!("interest = {} (total {})", num(val - p.f()), num(val));
    }
    let mut s = done(f.topic, format!("Find the {name}"), steps, answer, f.tip)?;
    if geo {
        let g = |c: char| known.iter().find(|k| k.0 == c).map(|k| num(k.1.f())).unwrap_or_else(|| if c == want { num(val) } else { String::new() });
        let u = |t: String| if t.is_empty() || units.first().is_none_or(|u| u.is_empty()) { t } else { format!("{t} {}", units[0]) };
        s.pic = match f.need.split('|').next()? {
            "rectangle" => Pic::Shape("rectangle", vec![u(g('l')), u(g('w'))]),
            "square" => Pic::Shape("rectangle", vec![u(g('a')), u(g('a'))]),
            "circle" => Pic::Shape("circle", vec![if g('r').is_empty() { u(g('d')) } else { u(g('r')) }]),
            "right triangle" => Pic::Shape("triangle", vec![u(g('a')), u(g('b')), u(g('c'))]),
            "triangle" => Pic::Shape("triangle", vec![u(g('b')), u(g('h')), String::new()]),
            _ => Pic::None,
        };
    }
    Some((score, s))
}

// ---------- chemistry ----------

const ELEMENTS: &str = "H Hydrogen 1.008,He Helium 4.0026,Li Lithium 6.94,Be Beryllium 9.0122,B Boron 10.81,C Carbon 12.011,N Nitrogen 14.007,O Oxygen 15.999,F Fluorine 18.998,Ne Neon 20.18,Na Sodium 22.99,Mg Magnesium 24.305,Al Aluminium 26.982,Si Silicon 28.085,P Phosphorus 30.974,S Sulfur 32.06,Cl Chlorine 35.45,Ar Argon 39.95,K Potassium 39.098,Ca Calcium 40.078,Sc Scandium 44.956,Ti Titanium 47.867,V Vanadium 50.942,Cr Chromium 51.996,Mn Manganese 54.938,Fe Iron 55.845,Co Cobalt 58.933,Ni Nickel 58.693,Cu Copper 63.546,Zn Zinc 65.38,Ga Gallium 69.723,Ge Germanium 72.63,As Arsenic 74.922,Se Selenium 78.971,Br Bromine 79.904,Kr Krypton 83.798,Rb Rubidium 85.468,Sr Strontium 87.62,Y Yttrium 88.906,Zr Zirconium 91.224,Nb Niobium 92.906,Mo Molybdenum 95.95,Tc Technetium 97,Ru Ruthenium 101.07,Rh Rhodium 102.91,Pd Palladium 106.42,Ag Silver 107.87,Cd Cadmium 112.41,In Indium 114.82,Sn Tin 118.71,Sb Antimony 121.76,Te Tellurium 127.6,I Iodine 126.9,Xe Xenon 131.29,Cs Caesium 132.91,Ba Barium 137.33,La Lanthanum 138.91,Ce Cerium 140.12,Pr Praseodymium 140.91,Nd Neodymium 144.24,Pm Promethium 145,Sm Samarium 150.36,Eu Europium 151.96,Gd Gadolinium 157.25,Tb Terbium 158.93,Dy Dysprosium 162.5,Ho Holmium 164.93,Er Erbium 167.26,Tm Thulium 168.93,Yb Ytterbium 173.05,Lu Lutetium 174.97,Hf Hafnium 178.49,Ta Tantalum 180.95,W Tungsten 183.84,Re Rhenium 186.21,Os Osmium 190.23,Ir Iridium 192.22,Pt Platinum 195.08,Au Gold 196.97,Hg Mercury 200.59,Tl Thallium 204.38,Pb Lead 207.2,Bi Bismuth 208.98,Po Polonium 209,At Astatine 210,Rn Radon 222,Fr Francium 223,Ra Radium 226,Ac Actinium 227,Th Thorium 232.04,Pa Protactinium 231.04,U Uranium 238.03,Np Neptunium 237,Pu Plutonium 244,Am Americium 243,Cm Curium 247,Bk Berkelium 247,Cf Californium 251,Es Einsteinium 252,Fm Fermium 257,Md Mendelevium 258,No Nobelium 259,Lr Lawrencium 262,Rf Rutherfordium 267,Db Dubnium 270,Sg Seaborgium 269,Bh Bohrium 270,Hs Hassium 270,Mt Meitnerium 278,Ds Darmstadtium 281,Rg Roentgenium 281,Cn Copernicium 285,Nh Nihonium 286,Fl Flerovium 289,Mc Moscovium 289,Lv Livermorium 293,Ts Tennessine 293,Og Oganesson 294";
/// (number, symbol, name, mass)
fn elements() -> impl Iterator<Item = (usize, &'static str, &'static str, &'static str)> {
    ELEMENTS.split(',').enumerate().filter_map(|(i, x)| {
        let mut p = x.split(' ');
        Some((i + 1, p.next()?, p.next()?, p.next()?))
    })
}
const COMPOUNDS: &[(&str, &str)] = &[
    ("water", "H2O"), ("carbon dioxide", "CO2"), ("carbon monoxide", "CO"), ("table salt", "NaCl"), ("sodium chloride", "NaCl"), ("methane", "CH4"), ("ammonia", "NH3"), ("glucose", "C6H12O6"), ("sulfuric acid", "H2SO4"), ("sulphuric acid", "H2SO4"), ("hydrochloric acid", "HCl"),
    ("nitric acid", "HNO3"), ("sodium hydroxide", "NaOH"), ("calcium carbonate", "CaCO3"), ("ethanol", "C2H5OH"), ("oxygen gas", "O2"), ("hydrogen gas", "H2"), ("nitrogen gas", "N2"), ("hydrogen peroxide", "H2O2"), ("ozone", "O3"), ("sucrose", "C12H22O11"), ("acetic acid", "CH3COOH"),
    ("baking soda", "NaHCO3"), ("sodium bicarbonate", "NaHCO3"), ("calcium hydroxide", "Ca(OH)2"), ("potassium permanganate", "KMnO4"), ("copper sulfate", "CuSO4"), ("copper sulphate", "CuSO4"), ("magnesium oxide", "MgO"), ("iron oxide", "Fe2O3"), ("rust", "Fe2O3"), ("calcium oxide", "CaO"), ("ammonium nitrate", "NH4NO3"),
];
/// "Ca(OH)2" -> [(Ca,1),(O,2),(H,2)]
fn atoms(f: &str) -> Option<Vec<(&'static str, i128)>> {
    let c: Vec<char> = f.chars().map(|c| "₀₁₂₃₄₅₆₇₈₉".chars().position(|x| x == c).map_or(c, |d| char::from_digit(d as u32, 10).unwrap())).collect();
    fn go(c: &[char], i: &mut usize, deep: u8) -> Option<Vec<(&'static str, i128)>> {
        let mut o: Vec<(&'static str, i128)> = vec![];
        let digits = |i: &mut usize| {
            let a = *i;
            while *i < c.len() && c[*i].is_ascii_digit() {
                *i += 1;
            }
            if a == *i { Some(1) } else { c[a..*i].iter().collect::<String>().parse::<i128>().ok().filter(|k| (1..1000).contains(k)) }
        };
        while *i < c.len() {
            let part = if c[*i] == '(' && deep < 3 {
                *i += 1;
                let p = go(c, i, deep + 1)?;
                (*i < c.len() && c[*i] == ')').then_some(())?;
                *i += 1;
                p
            } else if c[*i] == ')' && deep > 0 {
                return Some(o);
            } else {
                let two: String = c[*i..(*i + 2).min(c.len())].iter().collect();
                let one: String = c[*i..*i + 1].iter().collect();
                let e = elements().find(|e| e.1 == two && two.len() == 2).or_else(|| elements().find(|e| e.1 == one))?;
                *i += e.1.len();
                vec![(e.1, 1)]
            };
            let k = digits(i)?;
            for (s, n) in part {
                match o.iter_mut().find(|x| x.0 == s) {
                    Some(x) => x.1 += n * k,
                    None => o.push((s, n * k)),
                }
            }
        }
        (deep == 0 && !o.is_empty()).then_some(o)
    }
    go(&c, &mut 0, 0)
}
/// Atomic masses as school books use them: whole numbers, but 35.5 for chlorine and 63.5 for copper.
fn school_mass(s: &str) -> Rat {
    match s {
        "Cl" => r(71, 2),
        "Cu" => r(127, 2),
        _ => elements().find(|e| e.1 == s).and_then(|e| e.3.parse::<f64>().ok()).map_or(int(0), |m| int(m.round() as i128)),
    }
}
fn mass_of(f: &str) -> Option<(Rat, String)> {
    let a = atoms(f)?;
    let w = school_mass;
    let m = a.iter().fold(int(0), |t, (s, k)| t + w(s) * int(*k));
    let line = a.iter().map(|(s, k)| if *k > 1 { format!("{k} × {} ({s})", num(w(s).f())) } else { format!("{} ({s})", num(w(s).f())) }).collect::<Vec<_>>().join(" + ");
    Some((m, line))
}
/// H2O -> H₂O
pub fn low_digits(f: &str) -> String {
    let mut p = ' ';
    f.chars().map(|c| {
        let o = if let (Some(d), true) = (c.to_digit(10), p.is_alphabetic() || p == ')' || ('₀'..='₉').contains(&p)) { char::from_u32('₀' as u32 + d).unwrap() } else { c };
        p = o;
        o
    }).collect()
}
fn compound_in(q: &str) -> Option<String> {
    let l = q.to_lowercase();
    if let Some(c) = COMPOUNDS.iter().filter(|c| l.contains(c.0)).max_by_key(|c| c.0.len()) {
        return Some(c.1.into());
    }
    q.split(|c: char| c.is_whitespace() || ",?;:=".contains(c)).map(|w| w.trim_matches('.')).filter(|w| w.chars().next().is_some_and(|c| c.is_ascii_uppercase() || c == '(') && !["In", "I", "What", "How", "No", "He", "As", "At", "Be", "Os", "PV", "KE", "PE"].contains(w)).find(|w| atoms(w).is_some() && (w.len() > 1 || w.chars().any(|c| c.is_ascii_digit()) || q.len() < 40)).map(str::to_string)
}

pub fn chemistry(q: &str) -> Option<Solved> {
    let l = q.to_lowercase();
    let arrow = ["-->", "->", "→", "⟶", "=>", " = ", " yields ", " gives ", "="].into_iter().find(|a| q.contains(a));
    if let Some(a) = arrow {
        let strong = l.contains("balance") || a.contains('>') || a.contains('→') || a == "⟶" || a == " yields ";
        if strong {
            if let Some(s) = balance(q, a) {
                return Some(s);
            }
        }
    }
    let v = numbers(q);
    if l.contains(" ph ") || l.starts_with("ph ") || l.contains("poh") {
        // strong acids and bases only; weak ones need more information
        let conc = quantities(q).into_iter().find(|x| x.val.n > 0)?;
        let c = conc.val.f();
        let acid = ["hcl", "hno3", "hbr", "[h+]", "h+", "hydrogen ion", "hydrochloric", "nitric"].iter().any(|w| l.contains(w));
        let basic = ["naoh", "koh", "oh-", "sodium hydroxide"].iter().any(|w| l.contains(w));
        let two = l.contains("h2so4") || l.contains("ca(oh)2") || l.contains("ba(oh)2");
        if !(acid || basic) && !two || c > 10.0 {
            return None;
        }
        let c = if two { c * 2.0 } else { c };
        let base_ = basic || l.contains("(oh)2");
        let p = -c.log10();
        let ph = if base_ { 14.0 - p } else { p };
        let rd = |x: f64| num((x * 100.0).round() / 100.0);
        let mut steps = vec![st(format!("A strong {} splits up completely.", if base_ { "base" } else { "acid" }), format!("[{}] = {} mol/L", if base_ { "OH⁻" } else { "H⁺" }, num(c))), {
            let x = st("Take minus the log.", format!("−log({}) = {}", num(c), rd(p)));
            let k = p.round();
            if (p - k).abs() < 1e-9 && k > 0.0 {
                let up: String = (k as i64).to_string().chars().map(|d| "⁰¹²³⁴⁵⁶⁷⁸⁹".chars().nth(d as usize - 48).unwrap()).collect();
                crate::twelve::aside(x, &[format!("{} = 10⁻{up}", num(c)), format!("log 10⁻{up} = −{k}")])
            } else { x }
        }];
        if base_ {
            steps.push(st("pH and pOH add up to 14.", format!("14 − {} = {}", rd(p), rd(ph))));
        }
        return done("Chemistry", "Find the pH", steps, format!("pH = {}", rd(ph)), "Below 7 is acid, 7 is neutral, above 7 is a base.");
    }
    let has = |w: &[&str]| w.iter().any(|x| l.contains(x));
    if has(&["molar mass", "molecular mass", "molecular weight", "formula mass", "relative molecular", "gram formula", "moles", "mole of", "percent composition", "percentage composition", "number of molecules", "how many molecules", "% of "]) || has(&["mol "]) && has(&["mass"]) {
        let f = compound_in(q)?;
        let (m, line) = mass_of(&f)?;
        let nice_f = low_digits(&f);
        let mm = {
            let each: Vec<(Rat, i128, &str)> = atoms(&f)?.iter().map(|(s, k)| (school_mass(s), *k, *s)).collect();
            let mut w: Vec<String> = each.iter().map(|(m, _, s)| format!("{s} = {}", num(m.f()))).collect();
            w.extend(each.iter().filter(|e| e.1 > 1).map(|(m, k, _)| format!("{k} × {} = {}", num(m.f()), num((*m * int(*k)).f()))));
            if each.len() > 1 {
                w.push(format!("{} = {}", each.iter().map(|(m, k, _)| num((*m * int(*k)).f())).collect::<Vec<_>>().join(" + "), num(m.f())));
            }
            crate::twelve::aside(st("Add up the masses of all the atoms.", format!("{line} = {} g/mol", num(m.f()))), &w)
        };
        let qs = quantities(q);
        let mass = qs.iter().find(|x| x.dim == "mass");
        let mol = qs.iter().find(|x| x.dim == "mole");
        if has(&["composition", "percent of", "% of"]) {
            let a = atoms(&f)?;
            let w = school_mass;
            let p: Vec<String> = a.iter().map(|(s, k)| format!("{s} {}%", num(((w(s) * int(*k) / m).f() * 10000.0).round() / 100.0))).collect();
            return done("Chemistry", format!("What {nice_f} is made of"), vec![mm, st("Divide each part by the total and times 100.", p.join(",  "))], p.join(", "), "Part ÷ whole × 100.");
        }
        let molecules = has(&["molecules", "particles"]);
        if let (Some(x), true) = (mass, has(&["how many mole", "number of mole", "moles are", "moles in", "moles of", "find the mole", "molecules"])) {
            let g = x.si * int(1000);
            let k = g / m;
            let mut steps = vec![mm, st("Moles = mass ÷ molar mass.", format!("{} ÷ {} = {} mol", num(g.f()), num(m.f()), num(k.f())))];
            if molecules {
                steps.push(st("One mole is 6.022 × 10²³ particles.", format!("{} × 6.022 × 10²³ = {}", num(k.f()), num(k.f() * 6.022e23))));
                return done("Chemistry", format!("Molecules in {} g of {nice_f}", num(g.f())), steps, format!("{} molecules", num(k.f() * 6.022e23)), "Grams → moles → molecules.");
            }
            return done("Chemistry", format!("Moles in {} g of {nice_f}", num(g.f())), steps, format!("{} mol", num(k.f())), "Moles = grams ÷ molar mass.");
        }
        if let Some(x) = mol {
            if molecules {
                let y = x.val.f() * 6.022e23;
                return done("Chemistry", format!("Molecules in {} mol of {nice_f}", num(x.val.f())), vec![st("One mole is 6.022 × 10²³ particles.", format!("{} × 6.022 × 10²³ = {}", num(x.val.f()), num(y)))], format!("{} molecules", num(y)), "A mole is just a very big dozen.");
            }
            let y = x.val * m;
            return done("Chemistry", format!("Mass of {} mol of {nice_f}", num(x.val.f())), vec![mm, st("Mass = moles × molar mass.", format!("{} × {} = {} g", num(x.val.f()), num(m.f()), num(y.f())))], format!("{} g", num(y.f())), "Grams = moles × molar mass.");
        }
        if has(&["mass", "weight"]) && v.iter().all(|_| f.chars().any(|c| c.is_ascii_digit()) || v.is_empty()) {
            return done("Chemistry", format!("Molar mass of {nice_f}"), vec![st("Count the atoms.", atoms(&f)?.iter().map(|(s, k)| format!("{s}: {k}")).collect::<Vec<_>>().join(", ")), mm], format!("{} g/mol", num(m.f())), "Look up each atom on the periodic table and add.");
        }
    }
    None
}

fn balance(q: &str, arrow: &str) -> Option<Solved> {
    let (a, b) = q.split_once(arrow)?;
    let a = a.rsplit([':', '?']).next()?;
    let side = |s: &str| -> Option<Vec<String>> {
        let v: Vec<String> = s.split('+').map(|t| {
            let t = t.trim().split_whitespace().filter(|w| atoms(w.trim_start_matches(|c: char| c.is_ascii_digit()).trim_matches(|c| ".,?".contains(c))).is_some()).last().unwrap_or("");
            t.trim_start_matches(|c: char| c.is_ascii_digit()).trim_matches(|c| ".,?".contains(c)).to_string()
        }).collect();
        (!v.iter().any(|x| x.is_empty())).then_some(v)
    };
    let (l, rr) = (side(a)?, side(b)?);
    let all: Vec<&String> = l.iter().chain(&rr).collect();
    if all.len() < 2 || all.len() > 7 {
        return None;
    }
    let mut els: Vec<&str> = vec![];
    let parts: Vec<Vec<(&str, i128)>> = all.iter().map(|f| atoms(f)).collect::<Option<Vec<_>>>()?;
    for p in &parts {
        for (s, _) in p {
            if !els.contains(s) {
                els.push(s);
            }
        }
    }
    // every element gives one equation; solve for the counts
    let k = all.len();
    let mut m: Vec<Vec<Rat>> = els.iter().map(|e| (0..k).map(|j| {
        let c = parts[j].iter().find(|x| x.0 == *e).map_or(0, |x| x.1);
        int(if j < l.len() { c } else { -c })
    }).collect()).collect();
    let (mut row, mut lead) = (0, vec![]);
    for c in 0..k {
        let Some(p) = (row..m.len()).find(|i| m[*i][c].n != 0) else { continue };
        m.swap(row, p);
        let d = m[row][c];
        m[row].iter_mut().for_each(|x| *x = *x / d);
        for i in 0..m.len() {
            if i != row && m[i][c].n != 0 {
                let f = m[i][c];
                for j in 0..k {
                    m[i][j] = m[i][j] - f * m[row][j];
                }
            }
        }
        lead.push(c);
        row += 1;
        if row == m.len() {
            break;
        }
    }
    if lead.len() + 1 != k {
        return if lead.len() == k { done("Chemistry", "Balance the equation", vec![st("Compare the atoms on both sides.", els.join(", "))], "This can't be balanced. Check the formulas", "Atoms can't appear or vanish.") } else { None };
    }
    let free = (0..k).find(|c| !lead.contains(c))?;
    let mut x = vec![int(0); k];
    x[free] = int(1);
    for (i, c) in lead.iter().enumerate() {
        x[*c] = -m[i][free];
    }
    if x.iter().any(|q| q.n <= 0) {
        return None;
    }
    let (_, w) = primitive(&x);
    let text = |c: &dyn Fn(usize) -> i128| {
        let t = |r: std::ops::Range<usize>| r.map(|i| if c(i) == 1 { low_digits(all[i]) } else { format!("{} {}", c(i), low_digits(all[i])) }).collect::<Vec<_>>().join(" + ");
        format!("{} → {}", t(0..l.len()), t(l.len()..k))
    };
    let count = |e: &str, r: std::ops::Range<usize>, c: &dyn Fn(usize) -> i128| -> i128 { r.map(|i| c(i) * parts[i].iter().find(|x| x.0 == e).map_or(0, |x| x.1)).sum() };
    let one = |_: usize| 1;
    let fin = |i: usize| w[i];
    let before: Vec<String> = els.iter().map(|e| format!("{e}: {} and {}", count(e, 0..l.len(), &one), count(e, l.len()..k, &one))).collect();
    let after: Vec<String> = els.iter().map(|e| format!("{e}: {} and {}", count(e, 0..l.len(), &fin), count(e, l.len()..k, &fin))).collect();
    let ans = text(&fin);
    let ok = w.iter().all(|x| *x == 1);
    let one_side = |e: &str, r: std::ops::Range<usize>| r.filter_map(|i| parts[i].iter().find(|x| x.0 == e).map(|x| if w[i] == 1 { x.1.to_string() } else { format!("{} × {}", w[i], x.1) })).collect::<Vec<_>>().join(" + ");
    let same: Vec<String> = els.iter().map(|e| format!("{e}: {} = {}", one_side(e, 0..l.len()), one_side(e, l.len()..k))).collect();
    let count = crate::twelve::aside(st("Write the equation and count each atom, left and right.", text(&one)), &before);
    let put = st(if ok { "They already match." } else { "Put numbers in front until every atom matches. Never change the small numbers." }, ans.clone());
    let mut s = done("Chemistry", "Balance the equation", vec![count, if ok { put } else { crate::twelve::aside(put, &same) }, st("Count again to check.", after.join(",   "))], ans, "Atoms are never made or lost, only moved around.")?;
    s.check = "Every atom has the same count on both sides.".into();
    Some(s)
}

/// Things to look up rather than work out.
pub fn facts(q: &str) -> Option<Solved> {
    let l = format!(" {} ", q.to_lowercase().replace(['?', '.', ','], " "));
    let has = |w: &[&str]| w.iter().any(|x| l.contains(x));
    if has(&["atomic number", "atomic mass", "atomic weight", "chemical symbol", "symbol of", "symbol for", "electron config", "valence electron", "electronic config", "how many electrons", "how many protons"]) {
        let e = elements().find(|e| l.contains(&format!(" {} ", e.2.to_lowercase()))).or_else(|| elements().find(|e| e.1.len() == 2 && q.contains(&format!(" {}", e.1)) || q.trim_end_matches('?').ends_with(&format!(" {}", e.1))))
            .or_else(|| l.contains("aluminum").then(|| elements().nth(12)).flatten())?;
        let conf = config(e.0);
        let mut steps = vec![st(format!("{} is element number {}.", e.2, e.0), format!("symbol {}, atomic number {}, atomic mass {}", e.1, e.0, e.3))];
        let ans = if has(&["config"]) {
            steps.push(st("Fill the shells from the lowest energy up: 1s 2s 2p 3s 3p 4s 3d 4p…", conf.clone()));
            conf
        } else if has(&["symbol"]) { e.1.to_string() } else if has(&["mass", "weight"]) { format!("{} u", e.3) } else if has(&["valence"]) {
            let v = match e.0 { 2 => 2, _ => { let g = [2, 10, 18, 36, 54, 86].iter().rev().find(|g| e.0 > **g).copied().unwrap_or(0); let d = e.0 - g; if d <= 2 { d } else if g >= 18 && d <= 12 { return None } else if g >= 18 { (d - 10).min(8) } else { d } } };
            steps.push(st("Count the electrons in the last shell.", v.to_string()));
            v.to_string()
        } else { e.0.to_string() };
        return done("Chemistry", e.2, steps, ans, "The atomic number counts the protons. It is the element's ID card.");
    }
    if has(&[" formula "]) && has(&["what is the", "what's the", "formula for", "formula of", "give me the formula"]) {
        if let Some(c) = COMPOUNDS.iter().filter(|c| l.contains(c.0)).max_by_key(|c| c.0.len()) {
            return done("Chemistry", c.0, vec![st("Its formula says which atoms are inside and how many.", low_digits(c.1))], low_digits(c.1), "Small numbers count the atoms just before them.");
        }
        let f = F.iter().filter_map(|f| {
            let n = f.vars[0].1.split('|').filter(|n| l.contains(*n)).map(|n| n.len()).max()?;
            let need = f.need.split('|').any(|w| !w.is_empty() && l.contains(w));
            (need || f.need.is_empty()).then_some((n + need as usize * 20, f))
        }).rev().max_by_key(|x| x.0)?.1;
        let list = f.vars.iter().map(|v| format!("{} = {}{}", v.0, v.1.split('|').next().unwrap(), if base(v.2).is_empty() { String::new() } else { format!(" ({})", base(v.2)) })).collect::<Vec<_>>().join(", ");
        return done(f.topic, format!("Formula for {}", f.vars[0].1.split('|').next()?), vec![st("What the letters mean.", list)], f.look, f.tip);
    }
    None
}
fn config(z: usize) -> String {
    // the well-known exceptions a school course mentions
    let odd = match z { 24 => Some("[Ar] 3d⁵ 4s¹"), 29 => Some("[Ar] 3d¹⁰ 4s¹"), 47 => Some("[Kr] 4d¹⁰ 5s¹"), 79 => Some("[Xe] 4f¹⁴ 5d¹⁰ 6s¹"), 42 => Some("[Kr] 4d⁵ 5s¹"), 46 => Some("[Kr] 4d¹⁰"), 78 => Some("[Xe] 4f¹⁴ 5d⁹ 6s¹"), _ => None };
    if let Some(o) = odd {
        return o.into();
    }
    let mut left = z;
    let mut o = vec![];
    for (s, k) in [("1s", 2), ("2s", 2), ("2p", 6), ("3s", 2), ("3p", 6), ("4s", 2), ("3d", 10), ("4p", 6), ("5s", 2), ("4d", 10), ("5p", 6), ("6s", 2), ("4f", 14), ("5d", 10), ("6p", 6), ("7s", 2), ("5f", 14), ("6d", 10), ("7p", 6)] {
        if left == 0 {
            break;
        }
        let n = left.min(k);
        o.push(format!("{s}{}", sup(&n.to_string()).unwrap()));
        left -= n;
    }
    o.join(" ")
}
/// "H₂O" read out loud.
pub fn say(s: &str) -> String {
    spoken(s)
}

#[cfg(test)]
mod tests {
    use crate::solve::solve;
    #[test]
    fn science_answers() {
        let mut bad = vec![];
        for (q, want) in [
            ("A car travels 150 km in 3 hours. What is its speed?", "speed = 13.8889 m/s = 50 km/h"), ("How long does it take to travel 240 km at 60 km/h?", "time = 14400 s = 4 hours"), ("A train moves at 20 m/s for 30 s. How far does it go?", "distance = 600 m"),
            ("Find the force on a 5 kg box with an acceleration of 2 m/s^2", "force = 10 N"), ("What is the acceleration of a 1000 kg car pushed with a force of 500 N?", "acceleration = 0.5 m/s²"),
            ("A car starts from rest and accelerates at 3 m/s² for 5 s. Find its final velocity", "final velocity = 15 m/s"), ("A car starts from rest and accelerates at 2 m/s^2 for 10 seconds. How far does it travel?", "distance = 100 m"),
            ("A ball is dropped from a height of 20 m. How long does it take to hit the ground?", "time = 2.02031 s"), ("a car moving at 20 m/s stops in 4 s. find the acceleration", "acceleration = −5 m/s²"),
            ("a stone is dropped from 45 m. what is its speed when it hits the ground", "final velocity = 29.6985 m/s"), ("What is the kinetic energy of a 2 kg ball moving at 3 m/s?", "kinetic energy = 9 J"), ("find the potential energy of a 10 kg object at a height of 5 m", "potential energy = 490 J"),
            ("What is the weight of a 60 kg person?", "weight = 588 N"), ("A 12 V battery is connected to a 4 ohm resistor. Find the current", "current = 3 A"), ("find the power of a device using 230 V and 5 A", "power = 1150 W"), ("find the resistance if V = 10 V and I = 2 A", "resistance = 5 Ω"),
            ("a wave has frequency 50 Hz and wavelength 2 m. find its speed", "speed = 100 m/s"), ("density of an object with mass 500 g and volume 250 cm^3", "density = 2 g/cm³ = 2000 kg/m³"), ("a force of 200 N acts on an area of 4 m^2. calculate the pressure", "pressure = 50 Pa"),
            ("How much heat is needed to raise the temperature of 2 kg of water by 10°C if specific heat is 4200 J/kg°C", "heat = 84000 J"),
            ("find the area of a circle with radius 7 cm", "area = 49π cm² ≈ 153.938 cm²"), ("area of a rectangle with length 8 and width 5", "area = 40 square units"), ("what is the perimeter of a rectangle 8 cm long and 5 cm wide", "perimeter = 26 cm"), ("area of a triangle with base 10 cm and height 6 cm", "area = 30 cm²"),
            ("a right triangle has legs 3 and 4. find the hypotenuse", "hypotenuse = 5 units"), ("volume of a cylinder with radius 3 cm and height 10 cm", "volume = 90π cm³ ≈ 282.743 cm³"), ("volume of a sphere of radius 6", "volume = 288π cubic units ≈ 904.779 cubic units"),
            ("find the simple interest on 5000 at 8% for 3 years", "simple interest = 1200"), ("compound interest on $1000 at 10% for 2 years", "interest = 210 (total 1210)"),
            ("convert 5 km to miles", "3.10686 miles"), ("100 F to C", "37.7778 °C"), ("how many cm in 2 m", "200 cm"), ("convert 72 km/h to m/s", "20 m/s"),
            ("balance H2 + O2 -> H2O", "2 H₂ + O₂ → 2 H₂O"), ("Balance the equation: C3H8 + O2 → CO2 + H2O", "C₃H₈ + 5 O₂ → 3 CO₂ + 4 H₂O"), ("balance KMnO4 + HCl = KCl + MnCl2 + H2O + Cl2", "2 KMnO₄ + 16 HCl → 2 KCl + 2 MnCl₂ + 8 H₂O + 5 Cl₂"), ("Al + O2 -> Al2O3", "4 Al + 3 O₂ → 2 Al₂O₃"),
            ("molar mass of H2SO4", "98 g/mol"), ("how many moles are in 36 g of water", "2 mol"), ("what is the mass of 2 moles of NaCl", "117 g"),
            ("An object is placed 30 cm in front of a concave mirror of focal length 10 cm. Find the image distance.", "v = −15 cm, real and inverted, smaller (15 cm in front of the mirror)"),
            ("An object is placed at a distance of 10 cm from a convex mirror of focal length 15 cm. Find the position and nature of the image.", "v = 6 cm, virtual and upright, smaller (6 cm behind the mirror)"),
            ("An object is placed 15 cm from a convex lens of focal length 10 cm. Find the image distance.", "v = 30 cm, real and inverted, bigger (30 cm on the other side of the lens)"),
            ("An object is placed 30 cm from a concave lens of focal length 15 cm. Find the image distance.", "v = −10 cm, virtual and upright, smaller (10 cm on the same side as the object)"),
            ("An object is placed 10 cm in front of a concave mirror of focal length 15 cm. Find the image distance.", "v = 30 cm, virtual and upright, bigger (30 cm behind the mirror)"),
            ("A ball is thrown vertically upwards with a speed of 20 m/s. Find the maximum height reached. (Take g = 10 m/s²)", "distance = 20 m"),
            ("A stone is dropped from a height of 45 m. How long does it take to reach the ground? (g = 10 m/s²)", "time = 3 s"),
            ("A car moving at 72 km/h is brought to rest in 10 s. Find the retardation.", "acceleration = −2 m/s²"),
            ("Two resistors of 6 Ω and 3 Ω are connected in parallel. Find the equivalent resistance.", "R = 2 Ω"),
            ("Three resistors of 6 ohm each are connected in parallel. What is the equivalent resistance?", "R = 2 Ω"),
            ("Resistors of 2 Ω, 3 Ω and 5 Ω are connected in series. Find the total resistance.", "R = 10 Ω"), ("pH of 0.01 M HCl", "pH = 2"), ("what is the pH of 0.001 M NaOH", "pH = 11"),
            ("what is the atomic number of iron", "26"), ("electron configuration of sodium", "1s² 2s² 2p⁶ 3s¹"), ("chemical symbol of gold", "Au"), ("what is the formula for kinetic energy", "KE = ½mv²"), ("what is the formula for the area of a circle", "area = πr²"),
        ] {
            let got = solve(q).map(|s| s.answer).unwrap_or("-".into());
            if got != want {
                bad.push(format!("{q}\n    got  {got}\n    want {want}"));
            }
        }
        assert!(bad.is_empty(), "{} wrong:\n{}", bad.len(), bad.join("\n"));
    }
}
