//! glass-search-basic.tsx: click the field and wait: its layers bud off the end as droplets. Type
//! "n" and they melt back in, the best match completes the text and the field grows down into the
//! results; the Files layer answers a moment later and the chips line up. Press a droplet or a chip
//! to look in one layer alone; choose a result and the field empties.

use std::time::Duration;

use freya::prelude::*;
use freya_core::io::timer::timer;
use liquid_glass::*;

use super::{icons, menu::stage};

const FILES: [&str; 6] = ["Friday khutbah notes.md", "Hajj checklist.pdf", "Nawawi forty hadith.pdf", "Ramadan plan.md", "Sirah reading list.md", "Zakat sheet.xlsx"];

/// `[&_svg]:size-5`
fn icon(paths: &'static [&'static str]) -> Element {
    StrokeIcon::new(paths, 20., 1.5).into()
}

fn layers() -> Vec<GlassSearchLayer> {
    let item = GlassSearchItem::new;
    vec![
        GlassSearchLayer::new("apps", "Apps", icon(icons::LAYOUT_GRID)).items([
            item("calendar", "Calendar").keywords(["hijri"]),
            item("maps", "Maps"),
            item("notes", "Notes"),
            item("prayer-times", "Prayer times").keywords(["salah", "adhan"]),
            item("qibla", "Qibla").keywords(["compass", "kaaba"]),
            item("quran", "Quran").keywords(["mushaf"]),
        ]),
        // A layer that takes a while: it answers half a second later, and its results join the list then.
        GlassSearchLayer::new("files", "Files", icon(icons::FOLDER_01)).search(|query: String| async move {
            timer(Duration::from_millis(500)).await;
            let query = query.to_lowercase();
            FILES.iter().filter(|name| name.to_lowercase().contains(&query)).map(|name| GlassSearchItem::new(*name, *name).description("Documents")).collect()
        }),
        GlassSearchLayer::new("people", "People", icon(icons::USERS)).items([
            item("bilal", "Bilal ibn Rabah").description("The first muezzin"),
            item("muadh", "Muadh ibn Jabal").description("Teacher of Yemen"),
            item("musab", "Musab ibn Umayr").description("Envoy to Medina"),
            item("umar", "Umar ibn al-Khattab").description("Al-Faruq"),
        ]),
        GlassSearchLayer::new("actions", "Actions", icon(icons::ZAP)).items([
            item("new-note", "New note").keywords(["create", "write"]),
            item("sadaqah", "Give sadaqah").keywords(["charity", "donate"]),
            item("mute", "Mute for prayer").keywords(["silence", "quiet"]),
            item("night", "Night mode").keywords(["dark"]),
        ]),
    ]
}

#[derive(PartialEq)]
struct Demo;

impl Component for Demo {
    fn render(&self) -> impl IntoElement {
        let mut opened = use_state(|| None::<String>);
        // (Built once: the Files layer's search is the same closure on every render.)
        let layers = use_hook(layers);
        let placeholder = match opened.read().as_ref() {
            Some(name) => format!("Opened {name}. Search again"),
            None => "Search".to_string(),
        };
        // `h-[30rem]`; the field `w-full max-w-md`, in the stage's `px-6`. Three results at once:
        // the list stays inside the example.
        stage(
            480.,
            13,
            7,
            0.,
            rect().width(Size::fill()).padding((0., 24.)).center().child(
                rect().width(Size::fill()).max_width(Size::px(448.)).child(
                    GlassSearch::new("Search", layers)
                        .placeholder(placeholder)
                        .limit(3)
                        .width(Size::fill())
                        .on_action(move |(item, _): (GlassSearchItem, String)| opened.set(Some(item.label))),
                ),
            ),
        )
    }
}

pub fn demo() -> Element {
    Demo.into_element()
}
