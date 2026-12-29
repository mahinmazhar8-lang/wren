//! Writes a real PowerPoint file (.pptx) from a lesson: title, one idea per slide with its drawing, and a quiz.
use crate::{board, lesson::{Lesson, Style}, R};
use std::io::Write;

const CX: u32 = 12_192_000;
const CY: u32 = 6_858_000;

/// What the chat shows as a preview.
#[derive(Clone, Debug, Default, serde::Serialize)]
pub struct Slide {
    pub title: String,
    pub text: Vec<String>,
    #[serde(skip)]
    pub vis: String,
    pub cover: bool,
    /// A photo or generated picture in place of the drawing.
    #[serde(skip)]
    pub photo: Option<Photo>,
    /// Its file, for the preview.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pic: Option<String>,
}
#[derive(Clone, Debug, Default)]
pub struct Photo {
    pub data: Vec<u8>,
    /// "jpeg" or "png"
    pub kind: &'static str,
    pub size: (u32, u32),
    /// Who made it and under which licence; empty for a picture made by Wren.
    pub credit: String,
}
impl Slide {
    /// Equations, graphs and shapes say more than a photo.
    pub fn wants_photo(&self) -> bool {
        !self.vis.is_empty() && !["=", "!", "shape:", "plot:", "pie:", "count:"].iter().any(|k| self.vis.starts_with(k)) && !self.vis.contains("pie:") && self.vis != "bulb ^"
    }
    /// One simple thing the small picture maker draws well. Mixed scenes come out wrong, so those keep the drawing.
    pub fn simple_scene(&self) -> Option<&'static str> {
        const GOOD: &str = "leaf=a green leaf, close-up|plant=a green plant in sunlight|tree=a big green tree in a field|trees=a dense green forest|sun=the sun over a green field at sunrise|cloud=white clouds in a blue sky|cloud-rain=heavy monsoon rain over green fields|mountain=snowy Himalaya mountains|volcano=an erupting volcano|rocket=a rocket launch, fire and smoke|moon=the full moon in the night sky|world=planet Earth seen from space|galaxy=a spiral galaxy|star=a night sky full of stars|deer=a deer in a forest|fish=a colourful fish under water|butterfly=a butterfly on a flower|flower=a red flower, close-up|seedling=a small seedling in soil|mushroom=a mushroom in a forest|wheat=a golden wheat field|tractor=a tractor in a farm field|windmill=wind turbines on green hills|solar-panel=solar panels under a blue sky|train=a train crossing a bridge|ship=a big ship at sea|building-factory=a factory with tall chimneys|building-castle=an old palace with domes|bread=fresh bread on a table|apple=a red apple on a table|lemon=fresh lemons on a table|candle=clay oil lamps glowing at night|campfire=a campfire at night|iceberg=an iceberg in blue sea|beach=a sunny beach|rainbow=a rainbow over green hills|books=a stack of old books on a desk|bike=a bicycle on a road|ripple=a river between green hills|flood=a river in flood|cactus=a cactus in a desert";
        let first = self.vis.split_whitespace().next()?.split(':').next()?;
        GOOD.split('|').filter_map(|g| g.split_once('=')).find(|g| g.0 == first).map(|g| g.1)
    }
    /// The words on the drawing: what a photo should show.
    pub fn shows(&self) -> Vec<String> {
        let quoted: Vec<String> = self.vis.split('"').skip(1).step_by(2).map(|s| s.chars().filter(|c| c.is_alphabetic() || *c == ' ').collect::<String>().trim().to_string()).filter(|s| s.len() > 2).collect();
        if quoted.is_empty() { self.vis.split(['>', '+']).filter_map(|p| p.split_whitespace().next()).map(|w| w.replace('-', " ")).collect() } else { quoted }
    }
}
/// The last slide: thanks to the people whose photos are in it.
pub fn credits(slides: &[Slide], hi: bool) -> Option<Slide> {
    let mut v: Vec<String> = vec![];
    for (i, s) in slides.iter().enumerate() {
        if let Some(p) = &s.photo {
            v.push(format!("{}: {}", i + 1, if p.credit.is_empty() { if hi { "Wren ne banayi (AI picture)" } else { "Made by Wren (AI picture)" } } else { &p.credit }));
        }
    }
    (!v.is_empty()).then(|| Slide { title: if hi { "Pictures kahan se" } else { "Pictures" }.into(), text: v, ..Default::default() })
}

pub fn plan(l: &Lesson, s: Style) -> Vec<Slide> {
    let l = &l.clean();
    let mut v = vec![Slide { title: l.title.clone(), text: vec![l.opening(s)], vis: l.points.iter().map(|p| &p.vis).find(|v| !v.starts_with(['=', '!'])).cloned().unwrap_or_default(), cover: true, ..Default::default() }];
    for p in &l.points {
        let (text, vis) = (vec![l.line(p, s)], p.vis.clone());
        v.push(Slide { title: p.key.clone(), text, vis, cover: false, ..Default::default() });
    }
    if !l.remember.is_empty() {
        v.push(Slide { title: if l.lang.is_hi() { "Yaad rakho" } else { "Remember" }.into(), text: vec![l.remember.clone()], vis: "bulb ^".into(), cover: false, ..Default::default() });
    }
    if !l.quiz.is_empty() {
        v.push(Slide { title: if l.lang.is_hi() { "Chhota sa quiz" } else { "Quick quiz" }.into(), text: l.quiz.iter().enumerate().map(|(i, q)| format!("{}. {}", i + 1, q.ask)).collect(), vis: String::new(), cover: false, ..Default::default() });
        v.push(Slide { title: if l.lang.is_hi() { "Jawab" } else { "Answers" }.into(), text: l.quiz.iter().enumerate().map(|(i, q)| format!("{}. {}. {}", i + 1, q.right, q.why)).collect(), vis: String::new(), cover: false, ..Default::default() });
    }
    v
}

fn x(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}
fn emu(inches: f32) -> u32 {
    (inches * 914_400.0) as u32
}
fn text_box(id: u32, name: &str, at: [f32; 4], size: u32, colour: &str, bold: bool, lines: &[String], place: &str) -> String {
    let paras: String = lines.iter().map(|l| format!(
        "<a:p><a:pPr><a:spcAft><a:spcPts val=\"900\"/></a:spcAft></a:pPr><a:r><a:rPr lang=\"en-US\" sz=\"{size}\" b=\"{}\"><a:solidFill><a:srgbClr val=\"{colour}\"/></a:solidFill><a:latin typeface=\"{}\"/></a:rPr><a:t>{}</a:t></a:r></a:p>",
        bold as u8, if bold { "Georgia" } else { "Calibri" }, x(l)
    )).collect();
    format!(
        "<p:sp><p:nvSpPr><p:cNvPr id=\"{id}\" name=\"{name}\"/><p:cNvSpPr>{}</p:cNvSpPr><p:nvPr>{place}</p:nvPr></p:nvSpPr><p:spPr><a:xfrm><a:off x=\"{}\" y=\"{}\"/><a:ext cx=\"{}\" cy=\"{}\"/></a:xfrm><a:prstGeom prst=\"rect\"><a:avLst/></a:prstGeom><a:noFill/></p:spPr><p:txBody><a:bodyPr wrap=\"square\" anchor=\"{}\"><a:normAutofit/></a:bodyPr><a:lstStyle/>{paras}</p:txBody></p:sp>",
        if place.is_empty() { "" } else { "<a:spLocks noGrp=\"1\"/>" }, emu(at[0]), emu(at[1]), emu(at[2]), emu(at[3]), if name == "Title" { "b" } else { "t" }
    )
}
fn block(id: u32, at: [f32; 4], colour: &str) -> String {
    format!("<p:sp><p:nvSpPr><p:cNvPr id=\"{id}\" name=\"Shape {id}\"/><p:cNvSpPr/><p:nvPr/></p:nvSpPr><p:spPr><a:xfrm><a:off x=\"{}\" y=\"{}\"/><a:ext cx=\"{}\" cy=\"{}\"/></a:xfrm><a:prstGeom prst=\"rect\"><a:avLst/></a:prstGeom><a:solidFill><a:srgbClr val=\"{colour}\"/></a:solidFill><a:ln><a:noFill/></a:ln></p:spPr><p:txBody><a:bodyPr/><a:lstStyle/><a:p><a:endParaRPr lang=\"en-US\"/></a:p></p:txBody></p:sp>", emu(at[0]), emu(at[1]), emu(at[2]), emu(at[3]))
}

const NS: &str = "xmlns:a=\"http://schemas.openxmlformats.org/drawingml/2006/main\" xmlns:r=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships\" xmlns:p=\"http://schemas.openxmlformats.org/presentationml/2006/main\"";
const HEAD: &str = "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n";
const REL: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";
const TREE: &str = "<p:nvGrpSpPr><p:cNvPr id=\"1\" name=\"\"/><p:cNvGrpSpPr/><p:nvPr/></p:nvGrpSpPr><p:grpSpPr><a:xfrm><a:off x=\"0\" y=\"0\"/><a:ext cx=\"0\" cy=\"0\"/><a:chOff x=\"0\" y=\"0\"/><a:chExt cx=\"0\" cy=\"0\"/></a:xfrm></p:grpSpPr>";

/// Cuts the sides (or top and bottom) so a photo fills its frame.
fn crop((w, h): (u32, u32)) -> String {
    let (have, want) = (w as f32 / h.max(1) as f32, 1240.0 / 900.0);
    let cut = |k: f32| ((1.0 - k) * 50_000.0) as u32;
    if have > want { let c = cut(want / have); format!("<a:srcRect l=\"{c}\" r=\"{c}\"/>") } else { let c = cut(have / want); format!("<a:srcRect t=\"{c}\" b=\"{c}\"/>") }
}

pub fn pptx(slides: &[Slide]) -> R<Vec<u8>> {
    let mut z = zip::ZipWriter::new(std::io::Cursor::new(vec![]));
    let opt = zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
    let bad = |e: String| format!("The slides could not be made ({e}).");
    let mut put = |name: &str, data: &[u8]| -> R<()> {
        z.start_file(name, opt).map_err(|e| bad(e.to_string()))?;
        z.write_all(data).map_err(|e| bad(e.to_string()))
    };
    let rels = |v: &[(String, &str, String)]| format!("{HEAD}<Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\">{}</Relationships>", v.iter().map(|(i, t, to)| format!("<Relationship Id=\"{i}\" Type=\"{REL}/{t}\" Target=\"{to}\"/>")).collect::<String>());
    let n = slides.len();
    let types: String = (1..=n).map(|i| format!("<Override PartName=\"/ppt/slides/slide{i}.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.presentationml.slide+xml\"/>")).collect();
    put("[Content_Types].xml", format!("{HEAD}<Types xmlns=\"http://schemas.openxmlformats.org/package/2006/content-types\"><Default Extension=\"rels\" ContentType=\"application/vnd.openxmlformats-package.relationships+xml\"/><Default Extension=\"xml\" ContentType=\"application/xml\"/><Default Extension=\"png\" ContentType=\"image/png\"/><Default Extension=\"jpeg\" ContentType=\"image/jpeg\"/><Override PartName=\"/ppt/presentation.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.presentationml.presentation.main+xml\"/><Override PartName=\"/ppt/slideMasters/slideMaster1.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.presentationml.slideMaster+xml\"/><Override PartName=\"/ppt/slideLayouts/slideLayout1.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.presentationml.slideLayout+xml\"/><Override PartName=\"/ppt/theme/theme1.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.theme+xml\"/>{types}</Types>").as_bytes())?;
    put("_rels/.rels", rels(&[("rId1".into(), "officeDocument", "ppt/presentation.xml".into())]).as_bytes())?;
    let ids: String = (0..n).map(|i| format!("<p:sldId id=\"{}\" r:id=\"rId{}\"/>", 256 + i, i + 2)).collect();
    put("ppt/presentation.xml", format!("{HEAD}<p:presentation {NS}><p:sldMasterIdLst><p:sldMasterId id=\"2147483648\" r:id=\"rId1\"/></p:sldMasterIdLst><p:sldIdLst>{ids}</p:sldIdLst><p:sldSz cx=\"{CX}\" cy=\"{CY}\"/><p:notesSz cx=\"{CY}\" cy=\"9144000\"/></p:presentation>").as_bytes())?;
    let mut pr = vec![("rId1".to_string(), "slideMaster", "slideMasters/slideMaster1.xml".to_string())];
    pr.extend((0..n).map(|i| (format!("rId{}", i + 2), "slide", format!("slides/slide{}.xml", i + 1))));
    pr.push((format!("rId{}", n + 2), "theme", "theme/theme1.xml".into()));
    put("ppt/_rels/presentation.xml.rels", rels(&pr).as_bytes())?;
    put("ppt/slideMasters/slideMaster1.xml", format!("{HEAD}<p:sldMaster {NS}><p:cSld><p:bg><p:bgPr><a:solidFill><a:srgbClr val=\"FFFFFF\"/></a:solidFill><a:effectLst/></p:bgPr></p:bg><p:spTree>{TREE}</p:spTree></p:cSld><p:clrMap bg1=\"lt1\" tx1=\"dk1\" bg2=\"lt2\" tx2=\"dk2\" accent1=\"accent1\" accent2=\"accent2\" accent3=\"accent3\" accent4=\"accent4\" accent5=\"accent5\" accent6=\"accent6\" hlink=\"hlink\" folHlink=\"folHlink\"/><p:sldLayoutIdLst><p:sldLayoutId id=\"2147483649\" r:id=\"rId1\"/></p:sldLayoutIdLst><p:txStyles><p:titleStyle/><p:bodyStyle/><p:otherStyle/></p:txStyles></p:sldMaster>").as_bytes())?;
    put("ppt/slideMasters/_rels/slideMaster1.xml.rels", rels(&[("rId1".into(), "slideLayout", "../slideLayouts/slideLayout1.xml".into()), ("rId2".into(), "theme", "../theme/theme1.xml".into())]).as_bytes())?;
    let ph = |id: u32, n: &str, t: &str| format!("<p:sp><p:nvSpPr><p:cNvPr id=\"{id}\" name=\"{n}\"/><p:cNvSpPr><a:spLocks noGrp=\"1\"/></p:cNvSpPr><p:nvPr><p:ph type=\"{t}\"{}/></p:nvPr></p:nvSpPr><p:spPr/><p:txBody><a:bodyPr/><a:lstStyle/><a:p><a:endParaRPr lang=\"en-US\"/></a:p></p:txBody></p:sp>", if t == "body" { " idx=\"1\"" } else { "" });
    put("ppt/slideLayouts/slideLayout1.xml", format!("{HEAD}<p:sldLayout {NS} type=\"obj\" preserve=\"1\"><p:cSld name=\"Lesson\"><p:spTree>{TREE}{}{}</p:spTree></p:cSld><p:clrMapOvr><a:masterClrMapping/></p:clrMapOvr></p:sldLayout>", ph(2, "Title", "title"), ph(3, "Text", "body")).as_bytes())?;
    put("ppt/slideLayouts/_rels/slideLayout1.xml.rels", rels(&[("rId1".into(), "slideMaster", "../slideMasters/slideMaster1.xml".into())]).as_bytes())?;
    let col = |n: &str, c: &str| format!("<a:{n}><a:srgbClr val=\"{c}\"/></a:{n}>");
    let fill = "<a:solidFill><a:schemeClr val=\"phClr\"/></a:solidFill>";
    let ln = format!("<a:ln w=\"9525\">{fill}</a:ln>");
    let ef = "<a:effectStyle><a:effectLst/></a:effectStyle>";
    put("ppt/theme/theme1.xml", format!("{HEAD}<a:theme xmlns:a=\"http://schemas.openxmlformats.org/drawingml/2006/main\" name=\"Wren\"><a:themeElements><a:clrScheme name=\"Wren\">{}{}{}{}{}{}{}{}{}{}{}{}</a:clrScheme><a:fontScheme name=\"Wren\"><a:majorFont><a:latin typeface=\"Georgia\"/><a:ea typeface=\"\"/><a:cs typeface=\"\"/></a:majorFont><a:minorFont><a:latin typeface=\"Calibri\"/><a:ea typeface=\"\"/><a:cs typeface=\"\"/></a:minorFont></a:fontScheme><a:fmtScheme name=\"Wren\"><a:fillStyleLst>{fill}{fill}{fill}</a:fillStyleLst><a:lnStyleLst>{ln}{ln}{ln}</a:lnStyleLst><a:effectStyleLst>{ef}{ef}{ef}</a:effectStyleLst><a:bgFillStyleLst>{fill}{fill}{fill}</a:bgFillStyleLst></a:fmtScheme></a:themeElements></a:theme>",
        col("dk1", "17211F"), col("lt1", "FFFFFF"), col("dk2", "0F6157"), col("lt2", "F5F7F6"), col("accent1", "0F6157"), col("accent2", "C8402F"), col("accent3", "FFB84D"), col("accent4", "4A90D9"), col("accent5", "7BB662"), col("accent6", "8E6BBF"), col("hlink", "0F6157"), col("folHlink", "5A6865")).as_bytes())?;
    for (i, s) in slides.iter().enumerate() {
        let pic = !s.vis.is_empty();
        let mut r = vec![("rId1".to_string(), "slideLayout", "../slideLayouts/slideLayout1.xml".to_string())];
        let mut body = String::new();
        let long: usize = s.text.iter().map(|t| t.chars().count()).sum();
        if s.cover {
            body += &block(10, [0.0, 0.0, 0.35, 7.5], "0F6157");
            body += &text_box(2, "Title", [0.9, 1.0, if pic { 6.2 } else { 11.4 }, 2.2], 5000, "17211F", true, &[s.title.clone()], "<p:ph type=\"title\"/>");
            body += &text_box(3, "Text", [0.9, 3.4, if pic { 6.2 } else { 11.4 }, 2.6], 2400, "5A6865", false, &s.text, "<p:ph type=\"body\" idx=\"1\"/>");
        } else {
            body += &block(10, [0.75, 1.52, 1.1, 0.07], "C8402F");
            body += &text_box(2, "Title", [0.65, 0.45, 12.0, 1.0], 3600, "0F6157", true, &[s.title.clone()], "<p:ph type=\"title\"/>");
            body += &text_box(3, "Text", [0.65, 1.9, if pic { 5.7 } else { 12.0 }, 4.9], if long > 420 { 2200 } else if long > 160 { 2700 } else { 3200 }, "17211F", false, &s.text, "<p:ph type=\"body\" idx=\"1\"/>");
            body += &text_box(4, "Number", [12.3, 6.9, 0.8, 0.4], 1200, "5A6865", false, &[(i + 1).to_string()], "");
        }
        if pic {
            let drawn;
            let (data, kind, crop) = match &s.photo {
                Some(p) => (&p.data, p.kind, crop(p.size)),
                None => {
                    drawn = board::png(&board::picture(&s.vis, 1240, 900));
                    (&drawn, "png", String::new())
                }
            };
            put(&format!("ppt/media/image{}.{kind}", i + 1), data)?;
            r.push(("rId2".into(), "image", format!("../media/image{}.{kind}", i + 1)));
            let (px, py, pw) = if s.cover { (7.2, 1.7, 5.7) } else { (6.7, 1.9, 6.1) };
            body += &format!("<p:pic><p:nvPicPr><p:cNvPr id=\"5\" name=\"Drawing\" descr=\"{}\"/><p:cNvPicPr><a:picLocks noChangeAspect=\"1\"/></p:cNvPicPr><p:nvPr/></p:nvPicPr><p:blipFill><a:blip r:embed=\"rId2\"/>{crop}<a:stretch><a:fillRect/></a:stretch></p:blipFill><p:spPr><a:xfrm><a:off x=\"{}\" y=\"{}\"/><a:ext cx=\"{}\" cy=\"{}\"/></a:xfrm><a:prstGeom prst=\"rect\"><a:avLst/></a:prstGeom></p:spPr></p:pic>", x(&format!("Drawing for {}", s.title)), emu(px), emu(py), emu(pw), emu(pw * 900.0 / 1240.0));
        }
        put(&format!("ppt/slides/slide{}.xml", i + 1), format!("{HEAD}<p:sld {NS}><p:cSld><p:spTree>{TREE}{body}</p:spTree></p:cSld><p:clrMapOvr><a:masterClrMapping/></p:clrMapOvr></p:sld>").as_bytes())?;
        put(&format!("ppt/slides/_rels/slide{}.xml.rels", i + 1), rels(&r).as_bytes())?;
    }
    drop(put);
    Ok(z.finish().map_err(|e| bad(e.to_string()))?.into_inner())
}
