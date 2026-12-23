// UI state and rendering for the overview chat panel.
// This type owns local chat state and forwards committed messages to persistence/hooks.
// The pure data types (ChatMessage, Room, MessageSource, ...) live in
// humaipsy_core::chat_types so they're shared with the SQLite Store without pulling
// egui into the engine crate.

use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use egui::Ui;
use time::format_description::well_known::Rfc3339;
use time::OffsetDateTime;

use humaipsy_core::chat_types::{ChatMessage, Room, UiInbox};

pub use humaipsy_core::chat_types::MessageSource;

#[derive(Clone, Debug, Default)]
struct RenameRoomModalState {
    open: bool,
    input: String,
    target_id: Option<String>,
}

pub struct ChatExample {
    pub messages: Vec<ChatMessage>,
    pub message_timestamps: Vec<String>,
    pub inbox: UiInbox<PendingReply>,
    pub input_text: String,
    pub waiting_for_response: Arc<std::sync::Mutex<bool>>,
    pub main_input_enabled: bool,

    pub rooms: Vec<Room>,
    pub selected_room: Option<String>,
    pub room_mode_human_agent: bool,

    /// Bumped whenever the experiment moves on — a new run, a new trial, or a
    /// stop. An inference request captures the value it started with: the engine
    /// aborts it once the value changes, and the reply it carries is discarded by
    /// the UI, so a slow answer can never surface in the next trial.
    trial_epoch: Arc<AtomicU64>,

    rename_room: RenameRoomModalState,
    /// When the Copy button last put the transcript on the clipboard, as egui's
    /// frame clock in seconds — used to show a short "Copied" confirmation
    /// without adding a modal or a toast system.
    transcript_copied_at: Option<f64>,
}

/// What deleting a room from the sidebar did, returned to the caller so it can
/// react — an experiment writing into the deleted conversation must not be left
/// believing it is still running.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RoomDeletion {
    pub id: String,
    /// The room was the one on screen, i.e. the conversation the experiment was
    /// appending to.
    pub was_selected: bool,
}

/// A reply travelling from a spawned inference task back to the UI, tagged with
/// the trial it was requested for. The UI drops anything whose trial has already
/// ended, which is what keeps a slow answer out of the next trial's transcript.
#[derive(Clone, Debug)]
pub struct PendingReply {
    pub trial_epoch: u64,
    pub message: ChatMessage,
}

impl Default for ChatExample {
    fn default() -> Self {
        Self::new()
    }
}

impl ChatExample {
    pub fn set_rooms(&mut self, rooms: Vec<Room>) {
        self.rooms = rooms;
    }

    pub fn add_room(&mut self, name: String, store: &humaipsy_core::store::Store) {
        if let Ok(id) = store.create_conversation() {
            let _ = store.rename_conversation(&id, &name);
            self.rooms.push(Room::new(id.clone(), name));
            self.selected_room = Some(id);
        }
    }

    /// Renders the Overview sidebar (timer, participant ID, room management).
    /// `store` is the already-open chat database handle owned by the caller —
    /// this used to open its own second connection on every frame; now it
    /// reuses the one the caller already has. `participant_id` is the current
    /// experiment design's participant ID, owned by the caller's
    /// `OverviewChatUiState` (this module doesn't depend on that type).
    pub fn sidebar_ui(
        &mut self,
        ui: &mut Ui,
        store: &humaipsy_core::store::Store,
        participant_id: &str,
    ) -> Option<RoomDeletion> {
        let mut deleted_room: Option<RoomDeletion> = None;
        let rooms_section_height = ui.available_height();
        let rooms_list_height = 200.0;

        ui.allocate_ui_with_layout(
            egui::vec2(ui.available_width(), rooms_section_height),
            egui::Layout::top_down(egui::Align::Min),
            |ui| {
                egui::Frame::new()
                    .inner_margin(egui::Margin::symmetric(4, 0))
                    .show(ui, |ui| {
                        let value_row_width = ui.available_width().max(0.0);

                        ui.label(egui::RichText::new("Main Timer").strong().size(16.0));

                        ui.add_space(6.0);

                        let timer_value = humaipsy_core::timer::main_timer_display();
                        Self::render_full_width_value_row(ui, &timer_value, value_row_width);

                        Self::section_separator(ui);

                        ui.label(egui::RichText::new("Participant ID").strong().size(16.0));

                        ui.add_space(6.0);

                        let trimmed = participant_id.trim();
                        let participant_id_display = if trimmed.is_empty() { "NONE" } else { trimmed };
                        Self::render_full_width_value_row(ui, participant_id_display, value_row_width);

                        Self::section_separator(ui);

                        ui.label(egui::RichText::new("Room Settings").strong().size(16.0));

                        ui.add_space(6.0);

                        if ui.button("New Room").clicked() {
                            let name = format!("Room {}", self.rooms.len() + 1);
                            self.add_room(name, store);
                        }

                        if ui
                            .add_enabled(
                                self.selected_room.is_some(),
                                egui::Button::new("Clear Room"),
                            )
                            .on_hover_text("Clear messages in the current room")
                            .clicked()
                            && let Some(room_id) = self.selected_room.as_ref()
                        {
                            let _ = store.delete_messages_for_conversation(room_id);
                            self.messages.clear();
                            self.message_timestamps.clear();
                        }

                        if ui
                            .add_enabled(
                                self.selected_room.is_some(),
                                egui::Button::new("Rename Room"),
                            )
                            .on_hover_text("Rename the current room")
                            .clicked()
                        {
                            self.open_rename_room_modal();
                        }

                        Self::section_separator(ui);

                        let mut delete_room_id: Option<String> = None;
                        egui::ScrollArea::vertical()
                            .id_salt("overview_sidebar_rooms_scroll")
                            .max_height(rooms_list_height)
                            .auto_shrink([false, false])
                            .show(ui, |ui| {
                                for room in &self.rooms {
                                    let selected = self.selected_room.as_ref() == Some(&room.id);
                                    ui.horizontal(|ui| {
                                        let row_height = ui.spacing().interact_size.y;
                                        let x_width = row_height;
                                        let selectable_width =
                                            (ui.available_width() - x_width - ui.spacing().item_spacing.x)
                                                .max(0.0);
                                        let label = egui::Button::new(&room.name).selected(selected);
                                        if ui
                                            .add_sized(egui::vec2(selectable_width, row_height), label)
                                            .clicked()
                                        {
                                            self.selected_room = Some(room.id.clone());
                                        }
                                        if ui
                                            .add_sized(egui::vec2(x_width, row_height), egui::Button::new("x"))
                                            .on_hover_text("Delete room")
                                            .clicked()
                                        {
                                            delete_room_id = Some(room.id.clone());
                                        }
                                    });
                                }
                            });

                        if let Some(id) = delete_room_id {
                            let was_selected = self.selected_room.as_deref() == Some(id.as_str());
                            self.rooms.retain(|r| r.id != id);
                            let _ = store.delete_conversation(&id);
                            if was_selected {
                                self.selected_room = self.rooms.first().map(|r| r.id.clone());
                            }
                            deleted_room = Some(RoomDeletion { id, was_selected });
                        }
                    });
                    ui.separator();
                    ui.spacing_mut().item_spacing.y = 2.0;
            },
        );

        self.render_rename_room_modal(ui.ctx(), store);

        deleted_room
    }

    /// The whole visible transcript as plain text: `HH:MM:SS Sender` on its own
    /// line, the message body under it, and a blank line between messages.
    ///
    /// Includes system notices ("Moved to condition 1, trial 2"), because
    /// they are what a researcher needs when reading a run back.
    pub fn transcript_text(&self) -> String {
        let mut out = String::new();
        for (index, message) in self.messages.iter().enumerate() {
            let timestamp = self
                .message_timestamps
                .get(index)
                .map(String::as_str)
                .unwrap_or("");
            let sender = message.from.as_deref().unwrap_or("").trim();
            let header = match (timestamp.is_empty(), sender.is_empty()) {
                (false, false) => format!("{timestamp} {sender}"),
                (false, true) => timestamp.to_string(),
                (true, false) => sender.to_string(),
                (true, true) => String::new(),
            };
            if !header.is_empty() {
                out.push_str(&header);
                out.push('\n');
            }
            out.push_str(&message.content);
            out.push_str("\n\n");
        }

        let trimmed = out.trim_end();
        if trimmed.is_empty() {
            String::new()
        } else {
            format!("{trimmed}\n")
        }
    }

    /// Records that the transcript was copied at `now` (egui's frame clock).
    pub fn mark_transcript_copied(&mut self, now: f64) {
        self.transcript_copied_at = Some(now);
    }

    /// True for a couple of seconds after [`Self::mark_transcript_copied`], while
    /// the "Copied" confirmation should be visible.
    pub fn transcript_copied_recently(&self, now: f64) -> bool {
        self.transcript_copied_at
            .is_some_and(|copied_at| now - copied_at < 2.0)
    }

    fn section_separator(ui: &mut Ui) {
        ui.separator();
        ui.spacing_mut().item_spacing.y = 2.0;
    }

    fn render_full_width_value_row(ui: &mut Ui, value: &str, width: f32) {
        let height = ui.spacing().interact_size.y;
        // The vn-ui surface tokens, not the grey `inactive.bg_fill`: the timer
        // and participant values should read as data, like the form fields.
        let palette = vn_ui::theme::palette(ui.ctx());
        egui::Frame::new()
            .fill(palette.surface_3)
            .stroke(egui::Stroke::new(1.0, palette.border_2))
            .inner_margin(egui::Margin::symmetric(8, 1))
            .show(ui, |ui| {
                ui.set_height(height);
                ui.set_min_width(width);
                ui.set_max_width(width);
                ui.with_layout(
                    egui::Layout::left_to_right(egui::Align::Center),
                    |ui| {
                        ui.label(
                            egui::RichText::new(value)
                                .size(14.0)
                                .strong()
                                .color(palette.text),
                        );
                    },
                );
            });
    }

    fn open_rename_room_modal(&mut self) {
        let Some(target_id) = self.selected_room.clone() else {
            return;
        };

        let initial_name = self
            .rooms
            .iter()
            .find(|room| room.id == target_id)
            .map(|room| room.name.clone())
            .unwrap_or_default();

        self.rename_room.input = initial_name;
        self.rename_room.target_id = Some(target_id);
        self.rename_room.open = true;
    }

    fn render_rename_room_modal(&mut self, ctx: &egui::Context, store: &humaipsy_core::store::Store) {
        if !self.rename_room.open {
            return;
        }

        let mut is_open = true;
        let mut close_modal = false;
        egui::Window::new("Rename Room")
            .collapsible(false)
            .resizable(false)
            .movable(false)
            .fixed_size(egui::vec2(420.0, 140.0))
            .anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO)
            .open(&mut is_open)
            .show(ctx, |ui| {
                ui.label("New room name");
                ui.add_space(8.0);

                let response = ui.add(
                    egui::TextEdit::singleline(&mut self.rename_room.input)
                        .hint_text("Type room name")
                        .desired_width(360.0),
                );

                ui.add_space(10.0);
                let ok_clicked = ui.button("OK").clicked()
                    || (response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)));

                if ok_clicked {
                    let new_name = self.rename_room.input.trim().to_string();
                    if !new_name.is_empty()
                        && let Some(room_id) = self.rename_room.target_id.clone()
                    {
                        if let Some(room) = self.rooms.iter_mut().find(|room| room.id == room_id) {
                            room.name = new_name.clone();
                        }
                        let _ = store.rename_conversation(&room_id, &new_name);
                    }
                    close_modal = true;
                }
            });

        if close_modal {
            is_open = false;
        }

        self.rename_room.open = is_open;
    }

    pub fn current_timestamp_string() -> String {
        let now_secs = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();
        let day_secs = now_secs % 86_400;
        let hours = day_secs / 3_600;
        let minutes = (day_secs % 3_600) / 60;
        let seconds = day_secs % 60;
        format!("{hours:02}:{minutes:02}:{seconds:02}")
    }

    pub fn display_time_for_message(msg: &ChatMessage) -> String {
        if let Some(c) = &msg.correlation
            && let Ok(odt) = OffsetDateTime::parse(&c.timestamp_rfc3339, &Rfc3339)
        {
            let t = odt.time();
            return format!("{:02}:{:02}:{:02}", t.hour(), t.minute(), t.second());
        }
        Self::current_timestamp_string()
    }

    pub fn default_welcome() -> (ChatMessage, String) {
        let msg = ChatMessage {
            content: "humaipsy Started".to_string(),
            from: Some("System".to_string()),
            correlation: None,
            source: MessageSource::System,
            api_auto_respond: false,
            assistant_generation: None,
        };
        let ts = Self::display_time_for_message(&msg);
        (msg, ts)
    }

    pub fn new() -> Self {
        let inbox = UiInbox::new();
        let (welcome, ts) = Self::default_welcome();
        ChatExample {
            messages: vec![welcome],
            message_timestamps: vec![ts],
            inbox,
            input_text: String::new(),
            waiting_for_response: Arc::new(std::sync::Mutex::new(false)),
            main_input_enabled: true,
            rooms: Vec::new(),
            selected_room: None,
            room_mode_human_agent: true,
            trial_epoch: Arc::new(AtomicU64::new(0)),
            rename_room: RenameRoomModalState::default(),
            transcript_copied_at: None,
        }
    }

    pub fn hydrate(&mut self, messages: Vec<ChatMessage>, message_timestamps: Vec<String>) {
        self.messages = messages;
        self.message_timestamps = message_timestamps;
    }

    pub fn waiting_for_response(&self) -> &Arc<std::sync::Mutex<bool>> {
        &self.waiting_for_response
    }

    /// The trial an inference request started now belongs to. Capture it before
    /// spawning the task and send it back with the reply.
    pub fn trial_epoch(&self) -> u64 {
        self.trial_epoch.load(Ordering::SeqCst)
    }

    /// Shared handle for the cancellation check the engine performs while
    /// streaming (see [`humaipsy_core::ollama::OllamaStopEpoch`]).
    pub fn trial_epoch_handle(&self) -> Arc<AtomicU64> {
        Arc::clone(&self.trial_epoch)
    }

    /// Moves the chat on to a new trial: anything still generating for the
    /// previous one is cancelled, and its reply is discarded instead of being
    /// shown (or recorded) under the new trial.
    pub fn advance_trial_epoch(&self) {
        self.trial_epoch.fetch_add(1, Ordering::SeqCst);
        // Any reply still being awaited belongs to the trial that just ended, so
        // the "waiting for assistant response" spinner must stop with it rather
        // than hang around into the new trial.
        if let Ok(mut flag) = self.waiting_for_response.lock() {
            *flag = false;
        }
    }

    /// Drains the inbox, keeping only replies requested for the current trial.
    ///
    /// A reply tagged with an older epoch belongs to a trial that has already
    /// ended — typically a message sent at second 18 of a 20-second trial whose
    /// answer finished after the clock ran out. Dropping it here is what keeps
    /// that answer out of the next trial's transcript.
    pub fn drain_current_replies(&self) -> Vec<ChatMessage> {
        let current = self.trial_epoch();
        self.inbox
            .drain()
            .into_iter()
            .filter(|pending| pending.trial_epoch == current)
            .map(|pending| pending.message)
            .collect()
    }

    pub fn set_main_input_enabled(&mut self, enabled: bool) {
        self.main_input_enabled = enabled;
    }

}

#[cfg(test)]
mod tests {
    use super::*;

    fn message(content: &str, from: Option<&str>) -> ChatMessage {
        ChatMessage {
            content: content.to_string(),
            from: from.map(str::to_string),
            correlation: None,
            source: MessageSource::System,
            api_auto_respond: false,
            assistant_generation: None,
        }
    }

    #[test]
    fn transcript_text_keeps_sender_timestamp_and_order() {
        let mut chat = ChatExample::new();
        chat.hydrate(
            vec![
                message("No, I like aesthetics", Some("LUIS3")),
                message("Moved to condition 1, trial 1.", Some("System")),
                message("No sender here", None),
            ],
            vec![
                "00:35:37".to_string(),
                "00:35:43".to_string(),
                "00:35:44".to_string(),
            ],
        );

        let expected = concat!(
            "00:35:37 LUIS3\n",
            "No, I like aesthetics\n\n",
            "00:35:43 System\n",
            "Moved to condition 1, trial 1.\n\n",
            "00:35:44\n",
            "No sender here\n",
        );
        assert_eq!(chat.transcript_text(), expected);
    }

    #[test]
    fn transcript_text_ends_with_exactly_one_newline() {
        let chat = ChatExample::new();
        let text = chat.transcript_text();
        assert!(text.contains("humaipsy Started"));
        assert!(text.ends_with('\n'));
        assert!(!text.ends_with("\n\n"));
    }

    #[test]
    fn copy_feedback_shows_for_two_seconds() {
        let mut chat = ChatExample::new();
        assert!(!chat.transcript_copied_recently(10.0));

        chat.mark_transcript_copied(10.0);
        assert!(chat.transcript_copied_recently(10.5));
        assert!(chat.transcript_copied_recently(11.9));
        assert!(!chat.transcript_copied_recently(12.0));
    }

    fn pending(epoch: u64, content: &str) -> PendingReply {
        PendingReply {
            trial_epoch: epoch,
            message: message(content, Some("NO_NAME_2")),
        }
    }

    #[test]
    fn trial_epoch_only_moves_forward_and_is_shared_with_the_engine() {
        let chat = ChatExample::new();
        assert_eq!(chat.trial_epoch(), 0);

        // The engine's cancellation check must observe the bump through the same
        // handle the request captured.
        let handle = chat.trial_epoch_handle();
        chat.advance_trial_epoch();
        assert_eq!(chat.trial_epoch(), 1);
        assert_eq!(handle.load(Ordering::SeqCst), 1);

        chat.advance_trial_epoch();
        assert_eq!(chat.trial_epoch(), 2);
    }

    #[test]
    fn a_reply_from_a_finished_trial_never_reaches_the_chat() {
        // The scenario: the participant sends at second 18 of a 20-second trial,
        // the clock runs out, the trial advances, and only then does the model
        // finish. Its answer must not appear in the new trial.
        let chat = ChatExample::new();
        let tx = chat.inbox.sender();
        tx.send(pending(0, "answer for the trial that just ended"))
            .unwrap();

        // The trial ends: the epoch moves on before the reply is drained.
        chat.advance_trial_epoch();

        let kept: Vec<String> = chat
            .drain_current_replies()
            .into_iter()
            .map(|message| message.content)
            .collect();
        assert!(
            kept.is_empty(),
            "a reply requested for the previous trial must be dropped, got {kept:?}"
        );
    }

    #[test]
    fn a_reply_requested_for_the_current_trial_is_kept() {
        let chat = ChatExample::new();
        let tx = chat.inbox.sender();
        chat.advance_trial_epoch();
        chat.advance_trial_epoch();
        tx.send(pending(2, "answer for this trial")).unwrap();
        tx.send(pending(1, "late answer for an older trial")).unwrap();

        let kept: Vec<String> = chat
            .drain_current_replies()
            .into_iter()
            .map(|message| message.content)
            .collect();
        assert_eq!(kept, vec!["answer for this trial"]);
    }
}
