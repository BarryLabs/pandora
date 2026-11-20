//! Messages and result popups shown to the user.

use super::{App, MessageType, PopupMode};

impl App {
    pub(crate) fn set_message(&mut self, msg: String, msg_type: MessageType) {
        self.message = Some(msg);
        self.message_type = msg_type;
    }

    pub(crate) fn show_result(&mut self, message: String, is_error: bool) {
        self.show_popup = true;
        self.popup_mode = PopupMode::Result { message, is_error };
    }
}
