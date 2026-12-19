//! A Windows-native GPUI shell around the upstream VRM avatar maker.
//!
//! GPUI owns every native label, panel and button. The real three.js editor runs
//! unchanged in a Wry WebView child, served from the bundled `web/` folder by a
//! loopback-only thread in this process. Nothing leaves the machine.

mod bridge;
mod i18n;
mod server;

use std::path::PathBuf;

use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::{h_flex, v_flex};
use gpui_kit::*;
use gpui_webview::WebView;

const BG: u32 = 0x222428;
const PANEL: u32 = 0x2E3137;
const PANEL_HI: u32 = 0x393D44;
const WELL: u32 = 0x1A1C1F;
const INK: u32 = 0xECEAE4;
const MUTE: u32 = 0xA0A2A9;
const ACCENT: u32 = 0xFF6A1A;
const LED: u32 = 0xB6F23A;
const LINE: u32 = 0x3C4046;

fn c(hex: u32) -> Hsla {
    let r = ((hex >> 16) & 0xff) as f32 / 255.0;
    let g = ((hex >> 8) & 0xff) as f32 / 255.0;
    let b = (hex & 0xff) as f32 / 255.0;
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let l = (max + min) / 2.0;
    let d = max - min;
    let (h, s) = if d == 0.0 {
        (0.0, 0.0)
    } else {
        let s = d / (1.0 - (2.0 * l - 1.0).abs());
        let h = if max == r {
            ((g - b) / d) % 6.0
        } else if max == g {
            (b - r) / d + 2.0
        } else {
            (r - g) / d + 4.0
        };
        ((h + 6.0) % 6.0 / 6.0, s)
    };
    hsla(h, s, l, 1.0)
}

struct Studio {
    locale: i18n::Locale,
    webview: Entity<WebView>,
    web_dir: PathBuf,
    output_dir: PathBuf,
    active_section: usize,
    focus_handle: FocusHandle,
}

impl Studio {
    fn new(window: &mut Window, cx: &mut App) -> Entity<Self> {
        let locale = i18n::load_locale();
        let web_dir = server::find_web_dir();
        let port = server::start(web_dir.clone()).expect("Failed to start local asset server");
        let url = format!("http://127.0.0.1:{port}/editor/index.html");

        let output_dir = i18n::output_dir();
        let _ = i18n::ensure_output_dir(&output_dir);
        let download_dir = output_dir.clone();

        let webview = cx.new(|cx| {
            let builder = wry::WebViewBuilder::new()
                .with_url(url.clone())
                .with_download_started_handler(move |_url, path| {
                    let name = path
                        .file_name()
                        .map(|n| n.to_string_lossy().into_owned())
                        .unwrap_or_else(|| "avatar.vrm".to_string());
                    *path = download_dir.join(name);
                    true
                });
            WebView::build(builder, window, cx).expect("Failed to create embedded WebView")
        });

        cx.new(|cx| Self {
            locale,
            webview,
            web_dir,
            output_dir,
            active_section: 0,
            focus_handle: cx.focus_handle(),
        })
    }

    fn run_js(&self, cx: &mut App, js: &str) {
        let _ = self.webview.update(cx, |view, _| {
            let _ = view.evaluate_script(js);
        });
    }
}

impl Focusable for Studio {
    fn focus_handle(&self, _cx: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

fn accent_rule(active: bool) -> gpui_kit::Div {
    div()
        .w(px(2.))
        .h(px(20.))
        .rounded(px(1.))
        .bg(if active { c(ACCENT) } else { c(LINE) })
}

impl Render for Studio {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let win = window.bounds();
        let height = win.size.height.as_f32();
        let main_h = px((height - 88.0).max(200.0));
        let view_h = px((height - 156.0).max(150.0));
        let s = i18n::strings(self.locale);
        let lang_label: SharedString = match self.locale {
            i18n::Locale::En => "Language  EN  /  中文".into(),
            i18n::Locale::Zh => "语言  中文  /  EN".into(),
        };
        let status_text: SharedString = s.status_offline.into();
        let status_color = c(LED);

        let mut sidebar = v_flex()
            .w(px(232.))
            .h(main_h)
            .flex_shrink_0()
            .gap_1()
            .p_3()
            .bg(c(PANEL))
            .border_r_1()
            .border_color(c(LINE))
            .child(
                div()
                    .px_2()
                    .pb_2()
                    .text_size(px(11.))
                    .text_color(c(MUTE))
                    .child(s.section_header),
            );

        for (index, label) in s.sections.iter().enumerate() {
            let active = self.active_section == index;
            sidebar = sidebar.child(
                Button::new(format!("section-{}", index))
                    .label(*label)
                    .ghost()
                    .w_full()
                    .justify_start()
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.active_section = index;
                        let js = bridge::focus_section(index);
                        this.run_js(cx, &js);
                        cx.notify();
                    }))
                    .child(accent_rule(active)),
            );
        }

        let output_hint: SharedString = format!("{} · {}", s.footer_local, s.footer_hint).into();
        let webview = self.webview.clone();
        let download_label: SharedString = s.download_vrm.into();
        let open_label: SharedString = s.open_vrm.into();
        let glb_label: SharedString = s.download_glb.into();
        let surprise_label: SharedString = s.surprise.into();
        let link_label: SharedString = s.copy_link.into();
        let photo_label: SharedString = s.from_photo.into();

        v_flex()
            .size_full()
            .bg(c(BG))
            .text_color(c(INK))
            .child(
                h_flex()
                    .h(px(58.))
                    .flex_shrink_0()
                    .items_center()
                    .gap_3()
                    .px_4()
                    .bg(c(WELL))
                    .border_b_1()
                    .border_color(c(LINE))
                    .child(
                        div()
                            .w(px(30.))
                            .h(px(30.))
                            .rounded(px(4.))
                            .bg(c(ACCENT))
                            .flex()
                            .items_center()
                            .justify_center()
                            .child(
                                div()
                                    .text_size(px(16.))
                                    .text_color(c(WELL))
                                    .child("V"),
                            ),
                    )
                    .child(
                        v_flex()
                            .gap_0()
                            .child(
                                div()
                                    .text_size(px(14.))
                                    .text_color(c(INK))
                                    .child(s.app_title),
                            )
                            .child(
                                div()
                                    .text_size(px(11.))
                                    .text_color(c(MUTE))
                                    .child(s.app_subtitle),
                            ),
                    )
                    .child(div().flex_1())
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .px_2()
                            .py_1()
                            .rounded(px(4.))
                            .border_1()
                            .border_color(c(LINE))
                            .child(div().text_size(px(11.)).text_color(c(MUTE)).child(lang_label)),
                    )
                    .child(
                        Button::new("language")
                            .primary()
                            .label(match self.locale {
                                i18n::Locale::En => "切换中文",
                                i18n::Locale::Zh => "Switch to EN",
                            })
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.locale = this.locale.toggle();
                                let _ = i18n::save_locale(this.locale);
                                cx.notify();
                            })),
                    ),
            )
            .child(
                h_flex()
                    .h(main_h)
                    .child(sidebar)
                    .child(
                        v_flex()
                            .flex_1()
                            .h(main_h)
                            .min_w_0()
                            .child(
                                h_flex()
                                    .h(px(52.))
                                    .flex_shrink_0()
                                    .items_center()
                                    .gap_2()
                                    .px_3()
                                    .bg(c(PANEL))
                                    .border_b_1()
                                    .border_color(c(LINE))
                                    .child(
                                        div()
                                            .text_size(px(11.))
                                            .text_color(c(MUTE))
                                            .child(s.actions),
                                    )
                                    .child(
                                        Button::new("download-vrm")
                                            .primary()
                                            .label(download_label)
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                let js = bridge::click("download");
                                                this.run_js(cx, &js);
                                            })),
                                    )
                                    .child(
                                        Button::new("open-vrm")
                                            .label(open_label)
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                let js = bridge::click("open");
                                                this.run_js(cx, &js);
                                            })),
                                    )
                                    .child(
                                        Button::new("download-glb")
                                            .label(glb_label)
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                let js = bridge::click("download-glb");
                                                this.run_js(cx, &js);
                                            })),
                                    )
                                    .child(div().flex_1())
                                    .child(
                                        Button::new("surprise")
                                            .ghost()
                                            .label(surprise_label)
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                let js = bridge::click("surprise");
                                                this.run_js(cx, &js);
                                            })),
                                    )
                                    .child(
                                        Button::new("copy-link")
                                            .ghost()
                                            .label(link_label)
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                let js = bridge::click("share");
                                                this.run_js(cx, &js);
                                            })),
                                    )
                                    .child(
                                        Button::new("from-photo")
                                            .ghost()
                                            .label(photo_label)
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                let js = bridge::click("photo");
                                                this.run_js(cx, &js);
                                            })),
                                    ),
                            )
                            .child(
                                div()
                                    .h(view_h)
                                    .m_2()
                                    .rounded(px(4.))
                                    .border_1()
                                    .border_color(c(LINE))
                                    .bg(c(WELL))
                                    .child(webview),
                            ),
                    ),
            )
            .child(
                h_flex()
                    .h(px(30.))
                    .flex_shrink_0()
                    .items_center()
                    .gap_3()
                    .px_4()
                    .bg(c(WELL))
                    .border_t_1()
                    .border_color(c(LINE))
                    .child(
                        div()
                            .w(px(7.))
                            .h(px(7.))
                            .rounded_full()
                            .bg(status_color)
                            .child(""),
                    )
                    .child(div().text_size(px(11.)).text_color(c(MUTE)).child(status_text))
                    .child(div().flex_1())
                    .child(
                        div()
                            .text_size(px(11.))
                            .text_color(c(MUTE))
                            .child(output_hint),
                    ),
            )
    }
}

fn main() {
    // Required for a Wry child view to render inside a GPUI window on Windows.
    // It must be set before GPUI is initialized.
    #[cfg(target_os = "windows")]
    unsafe {
        std::env::set_var("GPUI_DISABLE_DIRECT_COMPOSITION", "true");
    }

    application().with_assets(assets::Assets).run(|cx| {
        init(cx);
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(Bounds {
                origin: point(px(60.), px(40.)),
                size: size(px(1400.), px(850.)),
            })),
            focus: true,
            ..Default::default()
        };
        open_window(options, cx, |window, cx| Studio::new(window, cx))
        .detach_and_log_err(cx);
    });
}
