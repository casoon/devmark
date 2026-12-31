//! Fenstertests für den Workspace: Was getippt wurde, geht beim Speichern, Nachladen, Schließen
//! und Beenden nicht verloren.

use std::path::PathBuf;
use std::sync::{Mutex, MutexGuard};
use std::time::Duration;

// Einzeln importiert: über `gpui_kit::*` käme `test` mit und verdeckte das `#[test]` im Makro.
use gpui_kit::{
    AppContext as _, Context, Entity, Focusable as _, TestAppContext, VisualTestContext, Window,
    WindowOptions,
};

use crate::{
    CloseTab, ExportTypst, Format, Quit, Save, ShowHistory, ToggleBlocks, Workspace,
    quit_through_workspace,
};

/// Notiz- und Datenordner kommen aus der Umgebung, deshalb läuft immer nur ein Test.
static ENVIRONMENT: Mutex<()> = Mutex::new(());

struct Fixture {
    dir: PathBuf,
    workspace: Entity<Workspace>,
    _environment: MutexGuard<'static, ()>,
}

impl Drop for Fixture {
    fn drop(&mut self) {
        std::fs::remove_dir_all(&self.dir).ok();
    }
}

impl Fixture {
    fn new(cx: &mut TestAppContext) -> (Self, VisualTestContext) {
        let environment = ENVIRONMENT.lock().unwrap_or_else(|err| err.into_inner());
        let dir = std::env::temp_dir().join(format!(
            "devmark-window-{}-{}",
            std::process::id(),
            std::time::UNIX_EPOCH.elapsed().unwrap().as_nanos()
        ));
        std::fs::create_dir_all(dir.join("work")).unwrap();
        // SAFETY: Nur diese Tests lesen die Variablen, und ENVIRONMENT lässt einen nach dem
        // anderen laufen.
        unsafe {
            std::env::set_var("DEVMARK_VAULT_DIR", dir.join("vault"));
            std::env::set_var("DEVMARK_DATA_DIR", dir.join("data"));
            std::env::remove_var("DEVMARK_BACKUP_DIR");
        }
        let root = dir.join("work");
        let (window, workspace) = cx.update(|cx| {
            gpui_kit::init(cx);
            let (window, workspace) =
                gpui_kit::open_window(WindowOptions::default(), cx, |window, cx| {
                    cx.new(|cx| Workspace::new(Some(root), None, window, cx))
                })
                .unwrap();
            quit_through_workspace(window, workspace.downgrade(), cx);
            (window, workspace)
        });
        let cx = VisualTestContext::from_window(window, cx);
        cx.run_until_parked();
        let fixture = Self {
            dir,
            workspace,
            _environment: environment,
        };
        (fixture, cx)
    }

    fn update<R>(
        &self,
        cx: &mut VisualTestContext,
        update: impl FnOnce(&mut Workspace, &mut Window, &mut Context<Workspace>) -> R,
    ) -> R {
        let result = cx.update(|window, cx| {
            self.workspace
                .update(cx, |workspace, cx| update(workspace, window, cx))
        });
        cx.run_until_parked();
        result
    }

    fn write(&self, path: &str, text: &str) -> PathBuf {
        let path = self.dir.join(path);
        std::fs::write(&path, text).unwrap();
        path
    }

    fn read(&self, path: &str) -> String {
        std::fs::read_to_string(self.dir.join(path)).unwrap()
    }

    fn create_note(&self, title: &str, text: &str, cx: &mut VisualTestContext) -> String {
        self.update(cx, |workspace, window, cx| {
            let notes = &mut workspace.notes.as_mut().unwrap().notes;
            let id = notes.create(title, text, None).unwrap().id;
            workspace.open_note(id.clone(), window, cx);
            id
        })
    }

    /// Tippt ans Ende des aktiven Tabs.
    fn type_at_end(&self, text: &'static str, cx: &mut VisualTestContext) {
        self.update(cx, |workspace, window, cx| {
            let editor = workspace.active_buffer().unwrap().editor.clone();
            editor.update(cx, |state, cx| {
                let end = state.value().len();
                state.set_selected_range(end..end, cx);
                state.insert(text, window, cx);
            });
        });
    }

    fn texts(&self, cx: &mut VisualTestContext) -> Vec<String> {
        self.update(cx, |workspace, _, cx| {
            let buffers = workspace.panes.iter().flat_map(|pane| pane.buffers.iter());
            buffers
                .map(|b| b.editor.read(cx).value().to_string())
                .collect()
        })
    }

    fn dirty(&self, cx: &mut VisualTestContext) -> Vec<bool> {
        self.update(cx, |workspace, _, _| {
            let buffers = workspace.panes.iter().flat_map(|pane| pane.buffers.iter());
            buffers.map(|b| b.dirty).collect()
        })
    }

    fn rescan(&self, cx: &mut VisualTestContext) {
        self.update(cx, |workspace, window, cx| {
            workspace.rescan_notes(window, cx)
        });
    }
}

fn autosave(cx: &mut VisualTestContext) {
    cx.executor().advance_clock(Duration::from_secs(2));
    cx.run_until_parked();
}

#[gpui::test]
fn typing_in_a_note_removed_outside_saves_it_again(cx: &mut TestAppContext) {
    let (fixture, mut cx) = Fixture::new(cx);
    let cx = &mut cx;
    fixture.create_note("Alt", "Text", cx);
    std::fs::rename(
        fixture.dir.join("vault/Alt.md"),
        fixture.dir.join("vault/Neu.md"),
    )
    .unwrap();
    fixture.rescan(cx);
    // Nur ansehen und Cmd-S legen die Notiz nicht wieder an.
    cx.dispatch_action(Save);
    assert!(!fixture.dir.join("vault/Alt.md").exists());

    fixture.type_at_end(" plus", cx);
    autosave(cx);
    assert_eq!(fixture.read("vault/Alt.md"), "Text plus");
    assert_eq!(fixture.read("vault/Neu.md"), "Text");
}

#[gpui::test]
fn a_note_open_in_both_panes_saves_what_was_typed_last(cx: &mut TestAppContext) {
    let (fixture, mut cx) = Fixture::new(cx);
    let cx = &mut cx;
    let id = fixture.create_note("Plan", "Text", cx);
    fixture.update(cx, |workspace, window, cx| {
        workspace.split = true;
        workspace.active_pane = 1;
        workspace.open_note(id, window, cx);
    });
    fixture.type_at_end(" rechts", cx);
    assert_eq!(fixture.texts(cx), ["Text rechts", "Text rechts"]);
    autosave(cx);
    assert_eq!(fixture.read("vault/Plan.md"), "Text rechts");

    fixture.update(cx, |workspace, _, _| workspace.active_pane = 0);
    fixture.type_at_end(" links", cx);
    autosave(cx);
    assert_eq!(fixture.read("vault/Plan.md"), "Text rechts links");
    assert_eq!(fixture.dirty(cx), [false, false]);
}

#[gpui::test]
fn a_file_open_in_both_panes_shares_unsaved_text(cx: &mut TestAppContext) {
    let (fixture, mut cx) = Fixture::new(cx);
    let cx = &mut cx;
    let path = fixture.write("work/a.txt", "eins");
    fixture.update(cx, |workspace, window, cx| {
        workspace.open_file(path.clone(), window, cx)
    });
    fixture.type_at_end(" zwei", cx);
    fixture.update(cx, |workspace, window, cx| {
        workspace.split = true;
        workspace.active_pane = 1;
        workspace.open_file(path, window, cx);
    });
    assert_eq!(fixture.texts(cx), ["eins zwei", "eins zwei"]);
    assert_eq!(fixture.dirty(cx), [true, true]);

    fixture.type_at_end(" drei", cx);
    cx.dispatch_action(Save);
    assert!(!cx.has_pending_prompt());
    assert_eq!(fixture.read("work/a.txt"), "eins zwei drei");
    assert_eq!(fixture.dirty(cx), [false, false]);
}

#[gpui::test]
fn restoring_a_revision_first_saves_what_was_just_typed(cx: &mut TestAppContext) {
    let (fixture, mut cx) = Fixture::new(cx);
    let cx = &mut cx;
    let id = fixture.create_note("Plan", "v1", cx);
    fixture.type_at_end(" v2", cx);
    autosave(cx);
    cx.dispatch_action(ShowHistory);
    fixture.type_at_end(" gerade getippt", cx);
    fixture.update(cx, |workspace, window, cx| {
        let notes = &workspace.notes.as_ref().unwrap().notes;
        let first = notes.revisions(&id).unwrap().pop().unwrap().id;
        workspace.restore_revision(&first, window, cx);
    });
    assert_eq!(fixture.read("vault/Plan.md"), "v1");
    let history: Vec<_> = fixture.update(cx, |workspace, _, _| {
        let notes = &workspace.notes.as_ref().unwrap().notes;
        let revisions = notes.revisions("Plan.md").unwrap();
        revisions.into_iter().map(|r| r.content).collect()
    });
    assert_eq!(history[0], "v1 v2 gerade getippt");
}

#[gpui::test]
fn block_view_follows_a_change_from_outside(cx: &mut TestAppContext) {
    let (fixture, mut cx) = Fixture::new(cx);
    let cx = &mut cx;
    fixture.create_note("Plan", "Eins\n\nZwei\n", cx);
    cx.dispatch_action(ToggleBlocks);
    std::thread::sleep(Duration::from_millis(20));
    fixture.write("vault/Plan.md", "Eins\n\nZwei\n\nVon Sync\n");
    fixture.rescan(cx);
    fixture.update(cx, |workspace, window, cx| {
        workspace.activate_block(0, true, window, cx);
        let view = workspace.active_buffer().unwrap().blocks.as_ref().unwrap();
        let input = view.active_input().unwrap();
        input.update(cx, |state, cx| state.insert(", neu", window, cx));
    });
    autosave(cx);
    assert_eq!(
        fixture.read("vault/Plan.md"),
        "Eins, neu\n\nZwei\n\nVon Sync\n"
    );
}

#[gpui::test]
fn formatting_in_block_view_applies_to_the_active_block(cx: &mut TestAppContext) {
    let (fixture, mut cx) = Fixture::new(cx);
    let cx = &mut cx;
    let text = "---\ntags: [a]\n---\n\nEins\n\nZwei\n";
    fixture.create_note("Plan", text, cx);
    cx.dispatch_action(ToggleBlocks);
    // Ohne aktiven Block ändert sich nichts.
    fixture.update(cx, |workspace, window, cx| {
        workspace.format(Format::Bold, window, cx)
    });
    autosave(cx);
    assert_eq!(fixture.read("vault/Plan.md"), text);

    fixture.update(cx, |workspace, window, cx| {
        workspace.activate_block(2, false, window, cx);
        let view = workspace.active_buffer().unwrap().blocks.as_ref().unwrap();
        let input = view.active_input().unwrap();
        input.update(cx, |state, cx| state.set_selected_range(0..4, cx));
        workspace.format(Format::Bold, window, cx);
    });
    autosave(cx);
    assert_eq!(
        fixture.read("vault/Plan.md"),
        "---\ntags: [a]\n---\n\nEins\n\n**Zwei**\n"
    );
}

#[gpui::test]
fn exporting_again_asks_before_replacing_an_edited_typst_file(cx: &mut TestAppContext) {
    let (fixture, mut cx) = Fixture::new(cx);
    let cx = &mut cx;
    let path = fixture.write("work/a.md", "# Titel\n");
    let export = |cx: &mut VisualTestContext| {
        fixture.update(cx, |workspace, window, cx| {
            workspace.open_file(path.clone(), window, cx);
            workspace.export_typst(&ExportTypst, window, cx);
        });
    };
    export(cx);
    let generated = fixture.read("work/a.typ");
    export(cx);
    assert!(!cx.has_pending_prompt(), "unverändert: keine Rückfrage");

    let edited = format!("{generated}\nVon Hand ergänzt\n");
    fixture.write("work/a.typ", &edited);
    export(cx);
    cx.simulate_prompt_answer("Abbrechen");
    cx.run_until_parked();
    assert_eq!(fixture.read("work/a.typ"), edited);
    export(cx);
    cx.simulate_prompt_answer("Ersetzen");
    cx.run_until_parked();
    assert_eq!(fixture.read("work/a.typ"), generated);

    // Ungesicherte Eingaben im offenen Tab zählen ebenso.
    fixture.type_at_end("ungesichert", cx);
    export(cx);
    assert!(cx.has_pending_prompt());
}

#[gpui::test]
fn quitting_after_closing_a_tab_asks_about_unsaved_files(cx: &mut TestAppContext) {
    let (fixture, mut cx) = Fixture::new(cx);
    let cx = &mut cx;
    let (a, b) = (
        fixture.write("work/a.txt", "a"),
        fixture.write("work/b.txt", "b"),
    );
    fixture.update(cx, |workspace, window, cx| {
        workspace.open_file(b, window, cx)
    });
    fixture.type_at_end(" geändert", cx);
    fixture.update(cx, |workspace, window, cx| {
        workspace.open_file(a, window, cx)
    });
    cx.dispatch_action(CloseTab);
    let focused = fixture.update(cx, |workspace, window, cx| {
        let editor = &workspace.active_buffer().unwrap().editor;
        editor.read(cx).focus_handle(cx).is_focused(window)
    });
    assert!(focused, "der nächste Tab hat den Fokus");
    cx.dispatch_action(Quit);
    assert!(cx.has_pending_prompt());
    cx.simulate_prompt_answer("Abbrechen");
    cx.run_until_parked();

    // Auch ganz ohne Fokus im Fenster.
    cx.update(|window, cx| window.blur(cx));
    cx.run_until_parked();
    cx.dispatch_action(Quit);
    assert!(cx.has_pending_prompt());
}

#[gpui::test]
fn saving_from_the_close_prompt_asks_about_changes_from_outside(cx: &mut TestAppContext) {
    let (fixture, mut cx) = Fixture::new(cx);
    let cx = &mut cx;
    let path = fixture.write("work/a.txt", "eins");
    fixture.update(cx, |workspace, window, cx| {
        workspace.open_file(path, window, cx)
    });
    fixture.type_at_end(" getippt", cx);
    std::thread::sleep(Duration::from_millis(20));
    fixture.write("work/a.txt", "von außen");

    cx.dispatch_action(CloseTab);
    cx.simulate_prompt_answer("Sichern");
    cx.run_until_parked();
    cx.simulate_prompt_answer("Abbrechen");
    cx.run_until_parked();
    assert_eq!(fixture.read("work/a.txt"), "von außen");
    assert_eq!(fixture.texts(cx), ["eins getippt"], "der Tab bleibt offen");

    cx.dispatch_action(CloseTab);
    cx.simulate_prompt_answer("Sichern");
    cx.run_until_parked();
    cx.simulate_prompt_answer("Überschreiben");
    cx.run_until_parked();
    assert_eq!(fixture.read("work/a.txt"), "eins getippt");
    assert!(fixture.texts(cx).is_empty(), "der Tab ist geschlossen");
}

#[gpui::test]
fn saving_from_the_quit_prompt_asks_about_changes_from_outside(cx: &mut TestAppContext) {
    let (fixture, mut cx) = Fixture::new(cx);
    let cx = &mut cx;
    let path = fixture.write("work/a.txt", "eins");
    fixture.update(cx, |workspace, window, cx| {
        workspace.open_file(path, window, cx)
    });
    fixture.type_at_end(" getippt", cx);
    std::thread::sleep(Duration::from_millis(20));
    fixture.write("work/a.txt", "von außen");

    cx.dispatch_action(Quit);
    cx.simulate_prompt_answer("Sichern");
    cx.run_until_parked();
    cx.simulate_prompt_answer("Abbrechen");
    cx.run_until_parked();
    assert_eq!(fixture.read("work/a.txt"), "von außen");
    assert_eq!(fixture.dirty(cx), [true]);
}
