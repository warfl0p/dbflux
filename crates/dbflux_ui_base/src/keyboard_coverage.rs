//! Keyboard coverage guard for rendered surfaces.
//!
//! Every element that runs an action on click shows up in the accessibility
//! tree of a rendered frame as a node supporting `AccessibleAction::Click`
//! (GPUI gives that action to every element with an `on_click` handler). A
//! surface test renders the surface, captures a frame with
//! [`FrameCapture`] and checks every such node with [`Coverage`] against the
//! surface's [`SurfaceRegistry`]: each element id must name the keyboard
//! path that runs the same action.
//!
//! The registry machinery — the pattern matching, the checks in both
//! directions, the frame capture — is product-neutral and lives in
//! `bolt::keyboard_coverage`, generic over a product's keyboard vocabulary.
//! This module is DBFlux's registration on it: the [`DbFluxKeymap`]
//! vocabulary (the `Command`/`ContextId` types the keymap dispatches, their
//! id strings, and the live-keymap lookup), the aliases every surface's
//! registry is declared with, and the dialog chrome the `Modal` primitive
//! draws.
//!
//! - [`KeyboardPath::Command`]: a command bound in one of the surface's key
//!   contexts (or a context they inherit from), or listed in the command
//!   palette when the test supplies it.
//! - [`KeyboardPath::TabStop`]: a control of a dialog, which keeps Tab inside
//!   it; the element must take focus.
//! - [`KeyboardPath::Menu`]: an entry of a keyboard-openable menu (the pane
//!   actions, a table or rail menu). The test builds the menu and passes its
//!   entry ids, so a removed entry fails the check.
//! - [`KeyboardPath::MouseOnly`]: an element with no keyboard path, with the
//!   reason. Reasons that start with `gap:` mark a known missing path.
//!
//! An element id the registry does not list fails the test, which is how a
//! new mouse-only action is stopped. A frame that draws another surface (a
//! document inside the workspace) hands that subtree to the other surface's
//! test with [`Coverage::delegate`]. Handlers that react to the mouse press
//! instead of the click never reach the accessibility tree; the static lint
//! (`python3 scripts/lint.py mouse-down`) covers those.

use bolt::keyboard_coverage::CoverageVocabulary;
use dbflux_app::keymap::{Command, ContextId};
use std::cell::RefCell;
use std::collections::{BTreeSet, HashMap};

/// DBFlux's keyboard vocabulary for the coverage registry.
///
/// The command and context types are the keymap's persisted vocabulary; the
/// bound check reads the effective keymap — the default bindings with the
/// user's overrides applied — the same way key dispatch does, including the
/// fallback to parent contexts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DbFluxKeymap;

impl CoverageVocabulary for DbFluxKeymap {
    type Command = Command;
    type Context = ContextId;

    fn command_id(command: Command) -> &'static str {
        command.id()
    }

    fn context_id(context: ContextId) -> &'static str {
        context.id()
    }

    fn is_bound(context: ContextId, command: Command) -> bool {
        crate::keymap::effective_keymap()
            .keys_for_command(context, command)
            .is_some()
    }
}

/// How the action of a clickable element is reached without the pointer.
pub type KeyboardPath = bolt::keyboard_coverage::KeyboardPath<DbFluxKeymap>;

/// One registry row: an element id pattern and its keyboard path.
pub type CoverageEntry = bolt::keyboard_coverage::CoverageEntry<DbFluxKeymap>;

/// The number of registry rows of each kind.
pub use bolt::keyboard_coverage::CoverageCounts;

/// The coverage registry of one surface: its element id patterns, and the
/// key contexts whose bindings (or their parents') its commands must have.
pub type SurfaceRegistry = bolt::keyboard_coverage::SurfaceRegistry<DbFluxKeymap>;

/// The checks a rendered frame is run against.
pub type Coverage = bolt::keyboard_coverage::Coverage<DbFluxKeymap>;

/// A rendered element that runs an action on click.
pub use bolt::keyboard_coverage::ClickableElement;

/// Every element of `frame` whose accessibility node supports a click, in
/// element path order.
pub use bolt::keyboard_coverage::clickable_elements;

/// Keeps the latest accessibility frame of the window it observes.
#[cfg(any(test, feature = "test-support"))]
pub use bolt::keyboard_coverage::FrameCapture;

/// The chrome of the `Modal` primitive every dialog is drawn in: its close
/// button answers Escape, which the Modal key context binds to Cancel.
pub const MODAL_CHROME: SurfaceRegistry = SurfaceRegistry {
    name: "dialog chrome",
    contexts: &[ContextId::Modal],
    entries: &[("modal-close", KeyboardPath::Command(Command::Cancel))],
};

/// Element ids that run a command, from the registries of every surface, so
/// a tooltip can name the command's shortcut.
#[derive(Default)]
struct ElementCommands {
    exact: HashMap<&'static str, (Command, &'static [ContextId])>,
    patterns: Vec<(&'static str, Command, &'static [ContextId])>,
    ambiguous: BTreeSet<&'static str>,
}

impl ElementCommands {
    fn new(registries: &[SurfaceRegistry]) -> Self {
        let mut commands = Self::default();

        for registry in registries {
            for (pattern, path) in registry.entries {
                let KeyboardPath::Command(command) = path else {
                    continue;
                };

                // A pattern matched by element path, not by id, cannot be
                // looked up from an id alone.
                if pattern.contains('.') {
                    continue;
                }

                if pattern.contains('*') {
                    commands
                        .patterns
                        .push((pattern, *command, registry.contexts));
                    continue;
                }

                match commands.exact.get(pattern) {
                    Some((existing, _)) if existing != command => {
                        commands.ambiguous.insert(pattern);
                    }
                    Some(_) => {}
                    None => {
                        commands
                            .exact
                            .insert(pattern, (*command, registry.contexts));
                    }
                }
            }
        }

        commands
    }

    fn lookup(&self, id: &str) -> Option<(Command, &'static [ContextId])> {
        if self.ambiguous.contains(id) {
            return None;
        }

        self.exact.get(id).copied().or_else(|| {
            self.patterns
                .iter()
                .find(|(pattern, _, _)| bolt::keyboard_coverage::glob_matches(pattern, id))
                .map(|(_, command, contexts)| (*command, *contexts))
        })
    }
}

/// Installs the lookup behind tooltip shortcuts (see
/// `dbflux_components::actions::tooltip_with_shortcut`): the element ids the
/// registries bind to a command, resolved to the command's current keys.
pub fn install_element_shortcuts(registries: &[SurfaceRegistry], cx: &mut gpui::App) {
    let commands = ElementCommands::new(registries);
    // Buttons ask for their tooltip's shortcut on every render, and resolving
    // one walks the keymap's bindings, so each id's answer is kept until the
    // keymap changes.
    let resolved: RefCell<ResolvedShortcuts> = RefCell::default();

    cx.set_global(dbflux_components::actions::ElementShortcuts(Box::new(
        move |id| {
            let mut resolved = resolved.borrow_mut();
            let revision = crate::keymap::keymap_revision();
            if resolved.revision != revision || resolved.labels.len() >= RESOLVED_SHORTCUTS_LIMIT {
                resolved.revision = revision;
                resolved.labels.clear();
            }
            if let Some(label) = resolved.labels.get(id) {
                return label.clone();
            }

            let label = commands.lookup(id).and_then(|(command, contexts)| {
                contexts
                    .iter()
                    .find_map(|context| crate::keymap::shortcut_label(*context, command))
            });
            resolved.labels.insert(id.to_string(), label.clone());
            label
        },
    )));
}

/// How many element ids [`install_element_shortcuts`] keeps answers for
/// before it starts over; ids built from row or tab keys would otherwise
/// grow it for the whole session.
const RESOLVED_SHORTCUTS_LIMIT: usize = 1024;

/// The shortcut labels resolved against one keymap revision.
#[derive(Default)]
struct ResolvedShortcuts {
    revision: u64,
    labels: HashMap<String, Option<gpui::SharedString>>,
}

#[cfg(test)]
mod tests {
    use super::{
        Coverage, ElementCommands, FrameCapture, KeyboardPath, MODAL_CHROME, SurfaceRegistry,
    };
    use crate::keymap::init_keymap;
    use dbflux_app::keymap::{Command, ContextId};
    use gpui::prelude::FluentBuilder as _;
    use gpui::{
        Context, InteractiveElement as _, IntoElement, ParentElement as _, Render,
        StatefulInteractiveElement as _, Styled as _, TestAppContext, Window, div,
    };

    struct Surface {
        extra: bool,
    }

    impl Render for Surface {
        fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
            div()
                .size_full()
                .child(div().id("run").on_click(|_, _, _| {}).child("Run"))
                .child(div().id("row-1").on_click(|_, _, _| {}).child("Row"))
                .child(div().id("grip").on_click(|_, _, _| {}).child("Grip"))
                .child(div().id("label").child("No click"))
                .child(
                    div()
                        .id("embedded")
                        .child(div().id("embedded-button").on_click(|_, _, _| {})),
                )
                .when(self.extra, |this| {
                    this.child(div().id("new-button").on_click(|_, _, _| {}).child("New"))
                })
        }
    }

    const SURFACE: SurfaceRegistry = SurfaceRegistry {
        name: "test surface",
        contexts: &[ContextId::SqlPreviewModal],
        entries: &[
            ("run", KeyboardPath::Command(Command::CopyPreview)),
            ("row-*", KeyboardPath::Menu("open-row")),
            ("grip", KeyboardPath::MouseOnly("resize grip")),
        ],
    };

    const SIDEBAR_SURFACE: SurfaceRegistry = SurfaceRegistry {
        name: "sidebar surface",
        contexts: &[ContextId::Sidebar],
        entries: SURFACE.entries,
    };

    fn render(cx: &mut TestAppContext, extra: bool) -> gpui::AccessibilityFrame {
        cx.update(init_keymap);
        let (_, window) = cx.add_window_view(|_, _| Surface { extra });
        let capture = FrameCapture::observe(window);
        capture.frame(window)
    }

    fn coverage() -> Coverage {
        Coverage::new(SURFACE)
            .delegate("embedded", "the embedded surface")
            .with_menu_entries(["open-row"])
    }

    #[test]
    fn element_commands_resolve_exact_ids_and_patterns_and_skip_conflicts() {
        const FIRST: SurfaceRegistry = SurfaceRegistry {
            name: "first",
            contexts: &[ContextId::Global],
            entries: &[
                ("bell", KeyboardPath::Command(Command::ToggleNotifications)),
                ("row-*", KeyboardPath::Command(Command::Cancel)),
                ("clash", KeyboardPath::Command(Command::Cancel)),
                ("menu-only", KeyboardPath::Menu("menu-only")),
            ],
        };
        const SECOND: SurfaceRegistry = SurfaceRegistry {
            name: "second",
            contexts: &[ContextId::Modal],
            entries: &[("clash", KeyboardPath::Command(Command::ToggleNotifications))],
        };

        let commands = ElementCommands::new(&[FIRST, SECOND]);

        assert_eq!(
            commands.lookup("bell").map(|(command, _)| command),
            Some(Command::ToggleNotifications)
        );
        assert_eq!(
            commands.lookup("row-7").map(|(command, _)| command),
            Some(Command::Cancel)
        );
        assert!(commands.lookup("clash").is_none());
        assert!(commands.lookup("menu-only").is_none());
        assert!(commands.lookup("unknown").is_none());
    }

    #[gpui::test]
    fn a_registered_surface_passes(cx: &mut TestAppContext) {
        let frame = render(cx, false);

        assert_eq!(coverage().problems(&frame), Vec::<String>::new());
        assert_eq!(coverage().assert_covered(&frame), ["grip", "row-1", "run"]);
    }

    #[gpui::test]
    fn an_unregistered_clickable_element_fails_with_the_fix(cx: &mut TestAppContext) {
        let frame = render(cx, true);

        let problems = coverage().problems(&frame);

        assert_eq!(problems.len(), 1, "{problems:?}");
        assert!(
            problems[0].starts_with("clickable element `new-button`"),
            "{problems:?}"
        );
        assert!(
            problems[0].contains("register the id in the coverage registry of the surface"),
            "{problems:?}"
        );
    }

    #[gpui::test]
    fn a_delegated_subtree_is_left_to_its_owner(cx: &mut TestAppContext) {
        let frame = render(cx, false);

        let problems = Coverage::new(SURFACE)
            .with_menu_entries(["open-row"])
            .problems(&frame);

        assert_eq!(problems.len(), 1, "{problems:?}");
        assert!(
            problems[0].starts_with("clickable element `embedded-button`"),
            "{problems:?}"
        );
    }

    #[gpui::test]
    fn a_missing_menu_entry_or_unbound_command_fails(cx: &mut TestAppContext) {
        let frame = render(cx, false);

        let problems = Coverage::new(SIDEBAR_SURFACE)
            .delegate("embedded", "the embedded surface")
            .problems(&frame);

        assert_eq!(problems.len(), 2, "{problems:?}");
        assert!(
            problems
                .iter()
                .any(|problem| problem.contains("command `copy_preview`")),
            "{problems:?}"
        );
        assert!(
            problems
                .iter()
                .any(|problem| problem.contains("menu entry `open-row`")),
            "{problems:?}"
        );

        let with_palette = Coverage::new(SIDEBAR_SURFACE)
            .delegate("embedded", "the embedded surface")
            .with_menu_entries(["open-row"])
            .with_palette([Command::CopyPreview]);
        assert_eq!(with_palette.problems(&frame), Vec::<String>::new());
    }

    #[gpui::test]
    fn an_element_takes_the_first_registry_that_lists_it(cx: &mut TestAppContext) {
        let frame = render(cx, false);

        let problems = Coverage::new(SIDEBAR_SURFACE)
            .with_surface(SURFACE)
            .delegate("embedded", "the embedded surface")
            .with_menu_entries(["open-row"])
            .problems(&frame);

        assert_eq!(problems.len(), 1, "{problems:?}");
        assert!(problems[0].contains("of sidebar surface"), "{problems:?}");
    }

    #[gpui::test]
    fn a_menu_pattern_accepts_a_generated_entry(cx: &mut TestAppContext) {
        const GENERATED: SurfaceRegistry = SurfaceRegistry {
            name: "generated menu",
            contexts: &[ContextId::SqlPreviewModal],
            entries: &[
                ("run", KeyboardPath::Command(Command::CopyPreview)),
                ("row-*", KeyboardPath::Menu("open-row-*")),
                ("grip", KeyboardPath::MouseOnly("resize grip")),
            ],
        };
        let frame = render(cx, false);

        let problems = Coverage::new(GENERATED)
            .delegate("embedded", "the embedded surface")
            .with_menu_entries(["open-row-7"])
            .problems(&frame);

        assert_eq!(problems, Vec::<String>::new());
    }

    #[gpui::test]
    fn a_tab_stop_must_take_focus(cx: &mut TestAppContext) {
        const TAB_STOPS: SurfaceRegistry = SurfaceRegistry {
            name: "dialog",
            contexts: &[ContextId::Modal],
            entries: &[
                ("run", KeyboardPath::TabStop),
                ("row-*", KeyboardPath::TabStop),
                ("grip", KeyboardPath::MouseOnly("resize grip")),
            ],
        };
        let frame = render(cx, false);

        let problems = Coverage::new(TAB_STOPS)
            .delegate("embedded", "the embedded surface")
            .problems(&frame);

        assert_eq!(problems.len(), 2, "{problems:?}");
        assert!(
            problems
                .iter()
                .all(|problem| problem.contains("takes no focus")),
            "{problems:?}"
        );
    }

    #[gpui::test]
    fn a_focusable_tab_stop_passes(cx: &mut TestAppContext) {
        struct Dialog {
            focus: gpui::FocusHandle,
        }

        impl Render for Dialog {
            fn render(
                &mut self,
                _window: &mut Window,
                _cx: &mut Context<Self>,
            ) -> impl IntoElement {
                div().size_full().child(
                    div()
                        .id("apply")
                        .track_focus(&self.focus)
                        .on_click(|_, _, _| {})
                        .child("Apply"),
                )
            }
        }

        const DIALOG: SurfaceRegistry = SurfaceRegistry {
            name: "dialog",
            contexts: &[ContextId::Modal],
            entries: &[("apply", KeyboardPath::TabStop)],
        };

        cx.update(init_keymap);
        let (_, window) = cx.add_window_view(|_, cx| Dialog {
            focus: cx.focus_handle(),
        });
        let capture = FrameCapture::observe(window);

        assert_eq!(
            Coverage::new(DIALOG).assert_covered(&capture.frame(window)),
            ["apply"]
        );
    }

    #[test]
    fn counts_split_gaps_from_other_mouse_only_rows() {
        const ROWS: SurfaceRegistry = SurfaceRegistry {
            name: "rows",
            contexts: &[],
            entries: &[
                ("a", KeyboardPath::Command(Command::RunQuery)),
                ("b", KeyboardPath::Menu("b")),
                ("c", KeyboardPath::MouseOnly("window chrome")),
                ("d", KeyboardPath::MouseOnly("gap: no key yet")),
                ("e", KeyboardPath::TabStop),
            ],
        };

        let counts = ROWS.counts();

        assert_eq!(
            (
                counts.command,
                counts.tab_stop,
                counts.menu,
                counts.mouse_only,
                counts.gap
            ),
            (1, 1, 1, 1, 1)
        );
    }

    #[test]
    fn the_dialog_chrome_registry_names_the_modal_cancel_command() {
        assert_eq!(MODAL_CHROME.name, "dialog chrome");
        assert_eq!(MODAL_CHROME.contexts, &[ContextId::Modal]);
        assert_eq!(
            MODAL_CHROME.entries,
            &[("modal-close", KeyboardPath::Command(Command::Cancel))]
        );
    }

    #[gpui::test]
    fn an_element_shortcut_follows_a_keymap_change(cx: &mut TestAppContext) {
        use dbflux_app::keymap::{BindingSlot, KeyChord, KeySequence, KeymapOverrides, Modifiers};

        let _keymap = crate::keymap::keymap_state_test_guard();
        const TREE: SurfaceRegistry = SurfaceRegistry {
            name: "tree",
            contexts: &[ContextId::DocumentTree],
            entries: &[(
                "cycle-view",
                KeyboardPath::Command(Command::CycleDocumentView),
            )],
        };
        cx.update(|cx| super::install_element_shortcuts(&[TREE], cx));
        let shortcut = |cx: &mut TestAppContext| {
            cx.update(|cx| {
                dbflux_components::actions::element_shortcut(
                    cx,
                    &gpui::ElementId::Name("cycle-view".into()),
                )
            })
        };
        let current =
            || crate::keymap::shortcut_label(ContextId::DocumentTree, Command::CycleDocumentView);

        let before = shortcut(cx);
        assert!(before.is_some());
        assert_eq!(before, current());
        assert_eq!(shortcut(cx), before, "a second lookup answers the same");

        let slot = BindingSlot::new(
            ContextId::DocumentTree,
            Command::CycleDocumentView,
            KeyChord::new("t", Modifiers::none()),
        )
        .with_predicate("DocumentTree && !Input");
        let mut overrides = KeymapOverrides::new();
        overrides.set(
            slot,
            Some(KeySequence::from(KeyChord::new("t", Modifiers::alt()))),
        );
        cx.update(|cx| crate::keymap::apply_keymap_overrides(overrides, cx));

        let after = shortcut(cx);
        assert_ne!(after, before, "the rebinding shows in the label");
        assert_eq!(after, current());
    }
}
