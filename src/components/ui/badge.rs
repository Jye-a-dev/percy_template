use percy_dom::prelude::*;

use crate::utils::cn::cn;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BadgeTone {
    Indigo,
    Emerald,
    Amber,
    Slate,
}

pub fn badge(label: &str, tone: BadgeTone) -> VirtualNodeWebSys {
    let tone_class = match tone {
        BadgeTone::Indigo => "border-indigo-500/30 bg-indigo-500/10 text-indigo-300",
        BadgeTone::Emerald => "border-emerald-500/30 bg-emerald-500/10 text-emerald-300",
        BadgeTone::Amber => "border-amber-500/30 bg-amber-500/10 text-amber-300",
        BadgeTone::Slate => "border-slate-700 bg-slate-800/80 text-slate-300",
    };

    let class_name = cn(&[
        "inline-flex items-center gap-1.5 rounded-full border px-2.5 py-0.5 text-xs font-medium",
        tone_class,
    ]);

    html! {
        <span class={class_name}>{ label }</span>
    }
}
