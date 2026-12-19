use crate::{EngineError, Session};
use serde_json::json;

#[test]
fn promotion_commands_are_not_registered() {
    let mut session = Session::new();
    for command in ["help.discord", "help.website", "help.appPage", "help.github", "help.links"] {
        assert!(matches!(session.execute(command, &json!({})), Err(EngineError::UnknownCommand(id) | EngineError::UnknownCommandNear(id, _)) if id == command));
    }
}
