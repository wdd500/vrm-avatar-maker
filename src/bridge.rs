//! Thin JavaScript sent to the untouched upstream editor.
//!
//! These strings only click existing buttons or open existing sections. They
//! never alter the avatar logic, the assets or the VRM writer.

pub fn click(id: &str) -> String {
    format!(
        "(function(){{var e=document.getElementById({:?});if(e){{e.click();return 'ok'}}return 'missing'}})()",
        id
    )
}

/// Open section `index` among the editor's `<details>` panels and scroll to it.
pub fn focus_section(index: usize) -> String {
    format!(
        "(function(){{var d=document.querySelectorAll('#panel > details');var e=d[{}];if(e){{e.open=true;e.scrollIntoView({{block:'center'}});return 'ok'}}return 'missing'}})()",
        index
    )
}

/// Report whether the live 3D preview finished loading, for the status LED.
pub fn preview_ready_probe() -> &'static str {
    "(function(){var l=document.getElementById('loading');var v=document.getElementById('view');if(!l||!v)return 'no';if(l.hidden||getComputedStyle(l).display==='none')return 'yes';return 'no'})()"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn click_targets_the_real_button() {
        assert!(click("download").contains("getElementById(\"download\")"));
    }

    #[test]
    fn section_index_is_used() {
        assert!(focus_section(3).contains("d[3]"));
    }
}
