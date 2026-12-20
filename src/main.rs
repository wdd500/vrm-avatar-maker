//! A Windows-native GPUI shell around the VRM avatar maker.
//!
//! GPUI owns the window; the real three.js editor runs full-window in a Wry
//! WebView child, served from the bundled `web/` folder by a loopback-only
//! thread in this process. Nothing leaves the machine. The language setting
//! (English / 中文) lives in the editor's own source and frame: the page shows
//! its EN/中文 switch in the panel header and saves the choice in the WebView's
//! localStorage. The shell seeds that choice on first run, follows it back
//! into its own title bar over wry's IPC, and asks for a folder before each
//! download so the file lands where the owner chose.

mod bridge;
mod folder;
mod i18n;
mod server;

use gpui_kit::component::{TitleBar, v_flex};
use gpui_kit::*;
use gpui_webview::WebView;

const BG: u32 = 0x222428;
const WELL: u32 = 0x1A1C1F;
const INK: u32 = 0xECEAE4;
const ACCENT: u32 = 0xFF6A1A;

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
}

impl Studio {
    fn new(window: &mut Window, cx: &mut App) -> Entity<Self> {
        let saved = i18n::load_locale();
        let web_dir = server::find_web_dir();
        let port = server::start(web_dir.clone()).expect("Failed to start local asset server");
        // The page's own language setting is carried in the address: every run
        // gets a new port, so the origin's storage cannot be the memory here.
        let url = format!(
            "http://127.0.0.1:{port}/editor/index.html?lang={}",
            saved.code()
        );

        let output_dir = i18n::output_dir();
        let _ = i18n::ensure_output_dir(&output_dir);

        // Seed the page's language (vrm-lang in localStorage) with the shell's
        // saved choice on first run, and receive the page's current choice
        // back over window.ipc so the title bar follows it.
        let metrics = std::env::var("VRM_DEBUG_METRICS").is_ok();
        let seed = bridge::lang_seed(saved.code(), metrics);
        let (lang_tx, lang_rx) = std::sync::mpsc::channel::<String>();
        let webview = cx.new(|cx| {
            let builder = wry::WebViewBuilder::new()
                .with_url(url.clone())
                .with_initialization_script(&seed)
                .with_ipc_handler(move |req: wry::http::Request<String>| {
                    let _ = lang_tx.send(req.into_body());
                })
                .with_download_started_handler(move |_url, path| {
                    // Ask where to put it before the WebView writes anything.
                    // Cancelling the dialog cancels the download.
                    if std::env::var("VRM_TEST_DOWNLOAD").is_ok() {
                        eprintln!("download started: {}", path.display());
                    }
                    let suggested = path
                        .file_name()
                        .map(|n| n.to_string_lossy().into_owned())
                        .unwrap_or_else(|| "avatar.vrm".to_string());
                    let initial = i18n::load_download_dir();
                    match folder::pick(&initial) {
                        Some(dir) => {
                            if std::env::var("VRM_TEST_DOWNLOAD").is_ok() {
                                eprintln!("folder chosen: {}", dir.display());
                            }
                            let _ = i18n::remember_folder(&dir);
                            *path = folder::destination(&dir, &suggested);
                            true
                        }
                        None => {
                            if std::env::var("VRM_TEST_DOWNLOAD").is_ok() {
                                eprintln!("folder dialog cancelled");
                            }
                            false
                        }
                    }
                });
            WebView::build(builder, window, cx).expect("Failed to create embedded WebView")
        });

        let zoom_view = webview.clone();
        let entity = cx.new(|_| Self { locale: saved, webview });

        // WebView2's default DPI handling can paint the page larger than the
        // window on high-DPI screens (the bottom bar disappears). VRM_WEB_ZOOM
        // lets a proof run measure the right factor; the shipped default is 1.
        if let Some(zoom) = std::env::var("VRM_WEB_ZOOM")
            .ok()
            .and_then(|s| s.parse::<f64>().ok())
        {
            let _ = zoom_view.update(cx, |view, _| view.set_zoom(zoom));
        }

        // The page reports its language over wry's IPC. Reading the channel on
        // a timer means the title bar follows a switch as it happens, instead
        // of waiting for the window to be activated again.
        let studio = entity.downgrade();
        cx.spawn(move |cx: &mut AsyncApp| {
            // The clone owns the context, so the loop below can hold it across awaits.
            let cx = cx.clone();
            async move {
                let mut ticks = 0u32;
                let test_download = std::env::var("VRM_TEST_DOWNLOAD").is_ok();
                let mut fired = false;
                loop {
                    ticks += 1;
                    cx.background_executor()
                        .timer(std::time::Duration::from_millis(200))
                        .await;
                    let mut chosen = None;
                    while let Ok(msg) = lang_rx.try_recv() {
                        match bridge::parse_report(&msg) {
                            bridge::Report::Metrics(viewport) => {
                                eprintln!("webview viewport {viewport}");
                            }
                            bridge::Report::Lang(code) => {
                                if metrics {
                                    eprintln!("page language {code}");
                                }
                                chosen = Some(if code == "en" { i18n::Locale::En } else { i18n::Locale::Zh });
                            }
                            bridge::Report::Other(_) => {}
                        }
                    }
                    if test_download && !fired && ticks > 50 && ticks % 10 == 0 {
                        let handle = studio.clone();
                        let _ = cx.update(|app| {
                            let Some(studio) = handle.upgrade() else { return };
                            studio.update(app, |this, cx| {
                                match this.webview.read(cx).raw().evaluate_script(
                                    "document.getElementById('download')?.click()",
                                ) {
                                    Ok(_) => {
                                        eprintln!("test: download click sent at tick {ticks}");
                                        fired = true;
                                    }
                                    Err(e) => eprintln!("test: click failed: {e}"),
                                }
                            });
                        });
                    }
                    let Some(locale) = chosen else { continue };
                    let _ = cx.update(|app| {
                        let Some(studio) = studio.upgrade() else { return };
                        studio.update(app, |this, cx| {
                            if this.locale != locale {
                                this.locale = locale;
                                let _ = i18n::save_locale(locale);
                                cx.notify();
                            }
                        });
                    });
                }
            }
        })
        .detach();
        entity
    }
}

impl Render for Studio {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let s = i18n::strings(self.locale);
        let webview = self.webview.clone();

        // The editor page fills the whole client area, exactly like the online
        // layout; its own EN/中文 switch sits in the panel header. The title
        // bar is plain window chrome and shows the app name in the page's
        // current language.
        v_flex()
            .size_full()
            .bg(c(BG))
            .text_color(c(INK))
            .child(
                TitleBar::new()
                    .child(
                        div()
                            .w(px(18.))
                            .h(px(18.))
                            .rounded(px(3.))
                            .bg(c(ACCENT))
                            .flex()
                            .items_center()
                            .justify_center()
                            .child(div().text_size(px(11.)).text_color(c(WELL)).child("V")),
                    )
                    .child(
                        div()
                            .text_size(px(12.))
                            .text_color(c(INK))
                            .child(s.app_title),
                    ),
            )
            .child(
                div()
                    .flex_1()
                    .w_full()
                    .bg(c(WELL))
                    .child(webview),
            )
    }
}

fn main() {
    // Required for a Wry child view to render inside a GPUI window on Windows.
    // It must be set before GPUI is initialized.
    #[cfg(target_os = "windows")]
    unsafe {
        std::env::set_var("GPUI_DISABLE_DIRECT_COMPOSITION", "true");
        // Where the WebView keeps its own storage: the page saves its language
        // there, so pinning the folder keeps that choice across restarts and
        // after the exe is moved. Read once, before the WebView2 runtime starts.
        let data_dir = i18n::webview_data_dir();
        let _ = std::fs::create_dir_all(&data_dir);
        std::env::set_var("WEBVIEW2_USER_DATA_FOLDER", &data_dir);
    }

    application().with_assets(assets::Assets).run(|cx| {
        init(cx);
        // Custom title bar (gpui-component TitleBar); the WebView fills the
        // rest of the client area, so the editor's own layout is untouched.
        // Default GPUI bounds fit the primary display's work area at any DPI
        // scaling.
        let options = WindowOptions {
            focus: true,
            ..TitleBar::window_options()
        };
        open_window(options, cx, |window, cx| Studio::new(window, cx))
            .detach_and_log_err(cx);
    });
}
