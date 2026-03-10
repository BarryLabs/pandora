#[derive(Clone, Copy, PartialEq)]
pub enum Screen {
    Launchers,
    Games,
    Actions,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Action {
    BackupPlain,
    BackupEncrypted,
    RestoreLatest,
    RestoreDecrypt,
    RestoreSpecific,
}

#[derive(Clone, PartialEq)]
pub enum PopupMode {
    None,
    Encrypt,
    Decrypt,
    SelectBackup,
    Confirm { action: Action },
    Result { message: String, is_error: bool },
}

#[derive(Clone, Copy, PartialEq)]
pub enum MessageType {
    Info,
    Error,
}
