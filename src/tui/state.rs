#[derive(Clone, Copy, PartialEq)]
pub enum Screen {
    Launchers,
    Games,
    Actions,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Action {
    Backup,
    RestoreLatest,
    RestoreSpecific,
}

#[derive(Clone, PartialEq)]
pub enum PopupMode {
    None,
    Encrypt,
    Decrypt,
    SelectBackup,
    ConfirmEncrypt,
    Confirm { action: Action },
    Result { message: String, is_error: bool },
}

#[derive(Clone, Copy, PartialEq)]
pub enum MessageType {
    Info,
    Error,
}
