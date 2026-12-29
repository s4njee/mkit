//! What a screen reader is told while the keyboard moves through a
//! `ContextMenu`. Runs on the main thread (macOS text system requirement), so
//! this target uses `harness = false`.

#[cfg(target_os = "macos")]
mod macos {
    use gpui_pre::{AppContext as _, Focusable as _, px, size};
    use mkit::{
        context_menu::{self, ContextMenu, MenuItem},
        core::theme,
    };
    use mkit_harness::AccessibilitySession;

    fn items() -> Vec<MenuItem> {
        vec![
            MenuItem::new("open", "Open"),
            MenuItem::new("with", "Open with").submenu(vec![MenuItem::new("viewer", "Viewer")]),
            MenuItem::new("pin", "Pin").checked(true),
        ]
    }

    fn focused(session: &AccessibilitySession<ContextMenu>) -> Vec<String> {
        let tree = session.tree().expect("tree");
        tree.nodes()
            .iter()
            .filter(|node| node.focused)
            .map(|node| format!("{} {}", node.aria_role(), node.name.as_deref().unwrap_or("-")))
            .collect()
    }

    pub fn focus_follows_the_active_item() {
        let mut session = AccessibilitySession::build(
            size(px(480.), px(320.)),
            |cx| {
                theme::set_light_theme(cx);
                cx.bind_keys(context_menu::default_key_bindings());
            },
            |_, cx| cx.new(|_| ContextMenu::controlled(items(), true)),
        )
        .expect("capture session");
        session
            .update(|menu, window, cx| menu.focus_handle(cx).focus(window, cx))
            .expect("focus the menu");
        assert_eq!(focused(&session), ["menuitem Open"]);

        session.dispatch_keystroke("down").expect("down");
        assert_eq!(focused(&session), ["menuitem Open with"]);

        // Both panes have an active row now; the one in the child pane has the focus.
        session.dispatch_keystroke("right").expect("right");
        assert_eq!(focused(&session), ["menuitem Viewer"]);
        let tree = session.tree().expect("tree");
        assert_eq!(tree.top_level().map(|node| node.aria_role()).collect::<Vec<_>>(), ["menu"]);
        // Only the row with a child pane says whether it is open.
        let expanded: Vec<_> = tree
            .nodes()
            .iter()
            .filter_map(|node| Some((node.name.clone()?, node.property("expanded")?.clone())))
            .collect();
        assert_eq!(
            expanded,
            [("Open with".to_owned(), mkit_harness::AccessibilityValue::Bool(true))]
        );

        session.dispatch_keystroke("left").expect("left");
        assert_eq!(focused(&session), ["menuitem Open with"]);
        session.dispatch_keystroke("down").expect("down");
        assert_eq!(focused(&session), ["menuitemcheckbox Pin"]);
    }
}

fn main() {
    #[cfg(target_os = "macos")]
    {
        macos::focus_follows_the_active_item();
        println!("context_menu_accessibility: 1 passed");
    }
    #[cfg(not(target_os = "macos"))]
    println!("context_menu_accessibility: skipped; AccessibilitySession requires macOS");
}
