//! The gallery's states of the Tools window: its two tools empty, with texts
//! that hold what is hard to see, and with what the window has to say of them.

use super::states::state;
use super::{Browser, State};
use crate::tools::ToolsWindow;

/// More characters than one chunk of the panel's list holds, so the gallery
/// has a list that is not drawn whole (`extension/src/view/tools.js`).
const LONG: usize = 450;

/// The Tools window open over the panel, with every row of its list beside
/// its model: the gallery hands the view the ones it asks for.
fn shown(name: &'static str, window: &ToolsWindow, shows: &'static str) -> State {
    let model = window.model();
    let open = model.strip_suffix('}').expect("an object");
    State {
        tools: Some(format!("{open},\"rows\":{}}}", window.rows(0, u32::MAX))),
        ..state(name, Browser::Chrome, ("", ""), &[], shows)
    }
}

fn pasted(into: &mut ToolsWindow, text: &str) {
    into.paste(&text.encode_utf16().collect::<Vec<u16>>());
}

fn comparing(first: &str, second: &str) -> ToolsWindow {
    let mut made = ToolsWindow::new("chromium", "linux");
    made.click("tool", 1);
    pasted(&mut made, first);
    made.click("second", 0);
    pasted(&mut made, second);
    made
}

pub(super) fn tool_texts() -> [State; 8] {
    let empty = ToolsWindow::new("chromium", "linux");
    let mut hidden = ToolsWindow::new("chromium", "linux");
    pasted(
        &mut hidden,
        "Jose\u{301}\u{200B} \u{202E}\u{1F469}\u{200D}\u{1F4BB}\r\n",
    );
    hidden.paste(&[0xD83D]);
    let mut evened = ToolsWindow::new("firefox", "win");
    pasted(&mut evened, "first line\nsecond line\n");
    let mut long = ToolsWindow::new("chromium", "linux");
    pasted(&mut long, &"0123456789".repeat(LONG / 10));
    let mut refused = ToolsWindow::new("chromium", "linux");
    pasted(&mut refused, "kept");
    refused.paste(&vec![0x61; ToolsWindow::paste_reach()]);
    [
        shown(
            "tools-empty",
            &empty,
            "Type or paste a text to see its characters.",
        ),
        shown("tools-hidden", &hidden, "ZERO WIDTH SPACE"),
        shown("tools-line-ends", &evened, "may have been a CR LF"),
        shown("tools-long", &long, "450"),
        shown("tools-refused", &refused, "Nothing was pasted"),
        shown(
            "tools-one-text",
            &comparing("only the first", ""),
            "Type or paste the second text",
        ),
        shown(
            "tools-differ",
            &comparing("total: 1\u{A0}234,50", "total: 1 234.50"),
            "NO-BREAK SPACE",
        ),
        shown(
            "tools-identical",
            &comparing("caf\u{E9}", "caf\u{E9}"),
            "identical",
        ),
    ]
}
