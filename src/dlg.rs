use rustydialogs::{MessageBox, MessageButtons, MessageIcon, TextInput, TextInputMode};

/// Present an acknowledgeable dialog with a title, message, and whether it is an error (true) or info (false)
pub fn dlg(title: &str, msg: &str, err: bool) {
    MessageBox {
        title,
        message: msg,
        icon: if err {
            MessageIcon::Error
        } else {
            MessageIcon::Info
        },
        buttons: MessageButtons::Ok,
        owner: None,
    }
    .show();
}

/// Get user input, taking a title for the dialog and description
pub fn uinput(title: &str, desc: &str) -> Option<String> {
    TextInput {
        title,
        message: desc,
        value: "",
        mode: TextInputMode::SingleLine,
        owner: None,
    }
    .show()
}
