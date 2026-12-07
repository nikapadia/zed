use editor::{Editor, EditorEvent};
use gpui::{App, Entity, Subscription};
use settings::Settings;
use ui::{Context, IntoElement, Label, LabelCommon, LabelSize, ParentElement, Render, Window, div};
use util::size::format_file_size;
use workspace::{HideStatusItem, StatusBarSettings, StatusItemView, item::ItemHandle};

#[derive(Default)]
pub struct FileSizeIndicator {
    file_size: Option<u64>,
    _observe_active_editor: Option<Subscription>,
}

impl FileSizeIndicator {
    fn update(&mut self, editor: &Entity<Editor>, cx: &mut Context<Self>) {
        let file_size = editor
            .read(cx)
            .active_buffer(cx)
            .and_then(|buffer| buffer.read(cx).file()?.disk_state().size());
        if self.file_size != file_size {
            self.file_size = file_size;
            cx.notify();
        }
    }
}

impl Render for FileSizeIndicator {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if !StatusBarSettings::get_global(cx).file_size_indicator {
            return div();
        }

        let Some(file_size) = self.file_size else {
            return div();
        };

        div().child(Label::new(format_file_size(file_size, false)).size(LabelSize::Small))
    }
}

impl StatusItemView for FileSizeIndicator {
    fn set_active_pane_item(
        &mut self,
        active_pane_item: Option<&dyn ItemHandle>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let Some(editor) = active_pane_item.and_then(|item| item.act_as::<Editor>(cx)) {
            // Re-read on every editor event: the size on disk changes on save or external reload,
            // and the active buffer can change within a multibuffer as the cursor moves.
            self._observe_active_editor = Some(cx.subscribe_in(
                &editor,
                window,
                |this, editor, _: &EditorEvent, _, cx| this.update(editor, cx),
            ));
            self.update(&editor, cx);
        } else {
            self.file_size = None;
            self._observe_active_editor = None;
        }
        cx.notify();
    }

    fn hide_setting(&self, _: &App) -> Option<HideStatusItem> {
        Some(HideStatusItem::new(|settings| {
            settings
                .status_bar
                .get_or_insert_default()
                .file_size_indicator = Some(false);
        }))
    }
}
