use percy_dom::event::MouseEventWebSys;
use percy_dom::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::{Event, HtmlInputElement, InputEvent};

use crate::components::ui::badge::{BadgeTone, badge};
use crate::components::ui::icons::{
    icon_check, icon_layers, icon_plus, icon_sparkles, icon_trash, icon_zap,
};
use crate::config::env::AppConfig;
use crate::features::example::api::{serialize_tasks_payload, tasks_endpoint};
use crate::features::example::services::ExampleStore;
use crate::features::example::types::{TaskFilter, TaskItem};
use crate::utils::cn::cn;

pub fn render_home_page(store: &ExampleStore) -> VirtualNodeWebSys {
    let config = AppConfig::load();
    let state = store.snapshot();
    let visible = store.visible_tasks();
    let stats = store.stats();
    let endpoint = tasks_endpoint(&config);
    let json_preview = serialize_tasks_payload(&state.tasks);

    let title_store = store.clone();
    let category_store = store.clone();
    let submit_store = store.clone();
    let clear_store = store.clone();

    let filter_buttons: Vec<VirtualNodeWebSys> =
        [TaskFilter::All, TaskFilter::Active, TaskFilter::Completed]
            .into_iter()
            .map(|filter| {
                let active = state.filter == filter;
                let btn_class = cn(&[
                    "rounded-lg px-3 py-1.5 text-xs font-medium transition cursor-pointer",
                    if active {
                        "bg-indigo-500 text-white shadow-sm shadow-indigo-500/30"
                    } else {
                        "bg-slate-800/80 text-slate-300 hover:bg-slate-700/80"
                    },
                ]);
                let store_clone = store.clone();
                html! {
                    <button
                        type="button"
                        class={btn_class}
                        onclick=move |_event: MouseEventWebSys| {
                            store_clone.set_filter(filter);
                            store_clone.rerender(render_home_page);
                        }
                    >
                        { filter.label() }
                    </button>
                }
            })
            .collect();

    let task_nodes: Vec<VirtualNodeWebSys> = if visible.is_empty() {
        vec![html! {
            <div class="rounded-xl border border-dashed border-slate-800 bg-slate-900/40 p-8 text-center text-sm text-slate-400">
                "Không có tác vụ nào trong bộ lọc hiện tại."
            </div>
        }]
    } else {
        visible
            .iter()
            .map(|task| render_task_row(store, task))
            .collect()
    };

    let feedback_node = if let Some(err) = &state.validation_error {
        html! {
            <p class="mt-2 text-xs font-medium text-rose-400">{ err }</p>
        }
    } else if let Some(msg) = &state.status_message {
        html! {
            <p class="mt-2 text-xs font-medium text-emerald-400">{ msg }</p>
        }
    } else {
        html! { <span class="hidden"></span> }
    };

    html! {
        <div id="app" class="min-h-screen bg-slate-950 text-slate-100">
            <div class="mx-auto max-w-5xl px-4 py-10 sm:px-6 lg:px-8">
                <header class="mb-8 flex flex-col gap-4 border-b border-slate-800/80 pb-8 sm:flex-row sm:items-end sm:justify-between">
                    <div class="space-y-3">
                        <div class="flex flex-wrap items-center gap-2">
                            { badge("Rust Wasm", BadgeTone::Indigo) }
                            { badge("Percy Virtual DOM", BadgeTone::Emerald) }
                            { badge("Tailwind CSS v4", BadgeTone::Amber) }
                        </div>
                        <h1 class="flex items-center gap-2.5 text-3xl font-bold tracking-tight text-white sm:text-4xl">
                            { icon_sparkles("h-7 w-7 text-indigo-400") }
                            <span>{ config.app_name }</span>
                        </h1>
                        <p class="max-w-2xl text-sm text-slate-400 sm:text-base">
                            "Kiến trúc Thin Entry + Feature-Based Hybrid với percy-dom diff/patch, xác thực dữ liệu bằng validator và quản lý trạng thái sạch bằng Rc<RefCell<...>>."
                        </p>
                    </div>
                    <div class="rounded-xl border border-slate-800 bg-slate-900/70 px-4 py-3 text-xs text-slate-400">
                        <div class="font-semibold text-slate-200">"API Endpoint"</div>
                        <code class="mt-1 block text-indigo-300">{ endpoint }</code>
                    </div>
                </header>

                <section class="mb-8 grid grid-cols-1 gap-4 sm:grid-cols-3">
                    <div class="rounded-2xl border border-slate-800 bg-slate-900/60 p-5">
                        <div class="flex items-center justify-between text-xs font-medium text-slate-400">
                            <span>"Tổng tác vụ"</span>
                            { icon_layers("text-indigo-400") }
                        </div>
                        <div class="mt-2 text-2xl font-bold text-white">{ stats.total.to_string() }</div>
                    </div>
                    <div class="rounded-2xl border border-slate-800 bg-slate-900/60 p-5">
                        <div class="flex items-center justify-between text-xs font-medium text-slate-400">
                            <span>"Đang thực hiện"</span>
                            { icon_zap("text-amber-400") }
                        </div>
                        <div class="mt-2 text-2xl font-bold text-amber-300">{ stats.active.to_string() }</div>
                    </div>
                    <div class="rounded-2xl border border-slate-800 bg-slate-900/60 p-5">
                        <div class="flex items-center justify-between text-xs font-medium text-slate-400">
                            <span>"Đã hoàn thành"</span>
                            { icon_check("text-emerald-400") }
                        </div>
                        <div class="mt-2 text-2xl font-bold text-emerald-300">{ stats.completed.to_string() }</div>
                    </div>
                </section>

                <main class="grid grid-cols-1 gap-6 lg:grid-cols-5">
                    <div class="space-y-6 lg:col-span-3">
                        <form
                            class="rounded-2xl border border-slate-800 bg-slate-900/70 p-5 shadow-lg shadow-black/20"
                            onsubmit=move |event: Event| {
                                event.prevent_default();
                                submit_store.submit_task();
                                submit_store.rerender(render_home_page);
                            }
                        >
                            <div class="mb-4 flex items-center justify-between">
                                <h2 class="text-base font-semibold text-white">"Thêm tác vụ mới"</h2>
                                { badge("validator::Validate", BadgeTone::Slate) }
                            </div>
                            <div class="grid grid-cols-1 gap-3 sm:grid-cols-3">
                                <input
                                    type="text"
                                    value={state.draft_title}
                                    placeholder="Nhập tiêu đề (3–80 ký tự)..."
                                    class="rounded-xl border border-slate-700 bg-slate-950 px-3.5 py-2.5 text-sm text-white placeholder-slate-500 outline-none focus:border-indigo-500 sm:col-span-2"
                                    oninput=move |event: InputEvent| {
                                        if let Some(target) = event.target()
                                            && let Ok(input) = target.dyn_into::<HtmlInputElement>()
                                        {
                                            title_store.set_draft_title(input.value());
                                            title_store.rerender(render_home_page);
                                        }
                                    }
                                />
                                <input
                                    type="text"
                                    value={state.draft_category}
                                    placeholder="Nhóm..."
                                    class="rounded-xl border border-slate-700 bg-slate-950 px-3.5 py-2.5 text-sm text-white placeholder-slate-500 outline-none focus:border-indigo-500"
                                    oninput=move |event: InputEvent| {
                                        if let Some(target) = event.target()
                                            && let Ok(input) = target.dyn_into::<HtmlInputElement>()
                                        {
                                            category_store.set_draft_category(input.value());
                                            category_store.rerender(render_home_page);
                                        }
                                    }
                                />
                            </div>
                            <div class="mt-3 flex items-center justify-between gap-3">
                                <div class="min-h-5 flex-1">{ feedback_node }</div>
                                <button
                                    type="submit"
                                    class="inline-flex cursor-pointer items-center gap-1.5 rounded-xl bg-indigo-600 px-4 py-2 text-sm font-medium text-white transition hover:bg-indigo-500"
                                >
                                    { icon_plus("h-4 w-4") }
                                    <span>"Thêm"</span>
                                </button>
                            </div>
                        </form>

                        <div class="rounded-2xl border border-slate-800 bg-slate-900/70 p-5">
                            <div class="mb-4 flex flex-wrap items-center justify-between gap-3">
                                <div class="flex items-center gap-2">{ filter_buttons }</div>
                                <button
                                    type="button"
                                    class="cursor-pointer text-xs font-medium text-slate-400 transition hover:text-rose-400"
                                    onclick=move |_event: MouseEventWebSys| {
                                        clear_store.clear_completed();
                                        clear_store.rerender(render_home_page);
                                    }
                                >
                                    "Dọn tác vụ xong"
                                </button>
                            </div>
                            <div class="space-y-2.5">{ task_nodes }</div>
                        </div>
                    </div>

                    <aside class="lg:col-span-2">
                        <div class="rounded-2xl border border-slate-800 bg-slate-900/70 p-5">
                            <div class="mb-3 flex items-center justify-between">
                                <h2 class="text-sm font-semibold text-white">"Trạng thái JSON (serde_json)"</h2>
                                { badge("Live VDOM", BadgeTone::Indigo) }
                            </div>
                            <pre class="max-h-96 overflow-auto rounded-xl border border-slate-800 bg-slate-950 p-3.5 text-xs leading-relaxed text-emerald-300">
                                <code>{ json_preview }</code>
                            </pre>
                        </div>
                    </aside>
                </main>
            </div>
        </div>
    }
}

fn render_task_row(store: &ExampleStore, task: &TaskItem) -> VirtualNodeWebSys {
    let task_id = task.id;
    let toggle_store = store.clone();
    let delete_store = store.clone();

    let check_btn_class = cn(&[
        "flex h-6 w-6 shrink-0 cursor-pointer items-center justify-center rounded-lg border transition",
        if task.completed {
            "border-emerald-500 bg-emerald-500/20 text-emerald-300"
        } else {
            "border-slate-700 bg-slate-950 text-transparent hover:border-indigo-400"
        },
    ]);

    let title_class = cn(&[
        "text-sm font-medium",
        if task.completed {
            "text-slate-500 line-through"
        } else {
            "text-slate-100"
        },
    ]);

    html! {
        <div class="flex items-center justify-between gap-3 rounded-xl border border-slate-800/90 bg-slate-950/70 px-3.5 py-3 transition hover:border-slate-700">
            <div class="flex min-w-0 items-center gap-3">
                <button
                    type="button"
                    class={check_btn_class}
                    onclick=move |_event: MouseEventWebSys| {
                        toggle_store.toggle_task(task_id);
                        toggle_store.rerender(render_home_page);
                    }
                >
                    { icon_check("h-3.5 w-3.5") }
                </button>
                <div class="min-w-0">
                    <p class={title_class}>{ task.title.clone() }</p>
                    <span class="text-xs text-slate-500">{ task.category.clone() }</span>
                </div>
            </div>
            <button
                type="button"
                class="cursor-pointer rounded-lg p-1.5 text-slate-500 transition hover:bg-rose-500/10 hover:text-rose-400"
                onclick=move |_event: MouseEventWebSys| {
                    delete_store.remove_task(task_id);
                    delete_store.rerender(render_home_page);
                }
            >
                { icon_trash("h-4 w-4") }
            </button>
        </div>
    }
}
