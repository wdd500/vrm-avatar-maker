//! Thin JavaScript that joins the native shell to the editor's own language
//! setting (`web/editor/i18n.js`).
//!
//! The translation lives in the editor's source: the page carries the EN/中文
//! dictionaries, its own EN/中文 switch, and persists the choice in
//! localStorage (which the WebView keeps across runs). This module only seeds
//! the first-run language from the shell's settings file, and listens for the
//! page's choice through wry's IPC (`window.ipc.postMessage`) so the native
//! title bar can follow it.

/// Initialization script, run before any page script.
///
/// With `metrics` the page also reports the viewport and pixel ratio it was
/// given, which the shell prints to stderr. A run with `VRM_DEBUG_METRICS=1`
/// uses it; shipped builds pass `false` and stay quiet.
pub fn lang_seed(code: &str, metrics: bool) -> String {
    let code = js_str(code);
    let probe = if metrics {
        "(function(){function m(){try{\
if(!window.ipc||!window.ipc.postMessage)return;\
var g=function(id){var e=document.getElementById(id);if(!e)return id+':-';var r=e.getBoundingClientRect();\
return id+':'+Math.round(r.left)+','+Math.round(r.top)+','+Math.round(r.width)+'x'+Math.round(r.height);};\
window.ipc.postMessage('metrics:'+innerWidth+'x'+innerHeight+'@'+devicePixelRatio+' '\
+g('side')+' '+g('view')+' '+g('download')+' '+g('download-glb')+' '+g('lang'));}catch(e){}}\
m();setTimeout(m,3000);setTimeout(m,9000)})();"
    } else {
        ""
    };
    format!(
        r#"(function(){{
  // The shell serves the page from a new port each run, so the address, not the
  // storage, carries the language it saved. The page reads it the same way.
  function fromUrl() {{
    try {{
      var v = new URLSearchParams(location.search).get('lang');
      return (v === 'en' || v === 'zh') ? v : null;
    }} catch (e) {{ return null; }}
  }}
  var want = fromUrl() || {code};
  try {{ if (!localStorage.getItem('vrm-lang')) localStorage.setItem('vrm-lang', want); }} catch (e) {{}}
  function report() {{
    try {{
      if (window.ipc && window.ipc.postMessage)
        window.ipc.postMessage('lang:' + (fromUrl() || localStorage.getItem('vrm-lang') || want));
    }} catch (e) {{}}
  }}
  // wry installs window.ipc when the page starts; report once it is there.
  if (document.readyState === 'loading') document.addEventListener('DOMContentLoaded', report);
  else report();
}})();
{probe}"#,
    )
}

/// One of the page's reports, sent with `window.ipc.postMessage`.
#[derive(Debug, PartialEq, Eq)]
pub enum Report<'a> {
    /// The language the page is showing now ("lang:en" / "lang:zh").
    Lang(&'static str),
    /// What viewport the page was given, only asked for by `VRM_DEBUG_METRICS=1`.
    Metrics(&'a str),
    /// Anything else the page may send later.
    Other(&'a str),
}

/// Read a message from the page.
pub fn parse_report(msg: &str) -> Report<'_> {
    if let Some(code) = match msg {
        "lang:en" => Some("en"),
        "lang:zh" => Some("zh"),
        _ => None,
    } {
        return Report::Lang(code);
    }
    if let Some(rest) = msg.strip_prefix("metrics:") {
        return Report::Metrics(rest);
    }
    Report::Other(msg)
}

fn js_str(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seed_carries_the_locale_and_the_ipc_report() {
        let js = lang_seed("zh", false);
        assert!(js.contains("'vrm-lang'"));
        assert!(js.contains("\"zh\""));
        assert!(js.contains("window.ipc.postMessage"));
        assert!(js.contains("'lang:'"));
        assert!(js.contains("URLSearchParams")); // the address carries the language
        assert!(!js.contains("metrics:")); // no probing in a shipped build
    }

    #[test]
    fn metrics_probe_is_only_asked_for_when_requested() {
        let js = lang_seed("en", true);
        assert!(js.contains("metrics:"));
        assert!(js.contains("devicePixelRatio"));
        assert!(js.contains("})();\n")); // each script separated, or the second is never run
        assert_eq!(
            parse_report("metrics:1536x1061@1.75"),
            Report::Metrics("1536x1061@1.75")
        );
        assert_eq!(parse_report("lang:zh"), Report::Lang("zh"));
    }

    #[test]
    fn parses_lang_messages() {
        assert_eq!(parse_report("lang:en"), Report::Lang("en"));
        assert_eq!(parse_report("lang:zh"), Report::Lang("zh"));
        assert_eq!(parse_report("avatar-handoff:ready"), Report::Other("avatar-handoff:ready"));
        assert_eq!(parse_report(""), Report::Other(""));
    }

    #[test]
    fn js_strings_escape_quotes() {
        assert_eq!(js_str("a\"b"), "\"a\\\"b\"");
    }
}
