pub mod appearance_ui;
pub mod chat;
pub mod presence_privacy;
pub mod utility_media;

use pyra_core::{CoreError, PyraRuntime};

pub use appearance_ui::{
    AlwaysAnimate, BetterFolders, ImageZoom, MemberCount, PinDMs, ShowHiddenChannels,
    TypingIndicators,
};
pub use chat::{
    ClearURLs, MessageLogger, QuickDelete, ReadAllMessagesButton, RevealAllSpoilers, SilentTyping,
    TimestampFormat, Translate,
};
pub use presence_privacy::{AccountSwitcher, AutoIdle, CustomRPC, DoNotTrack, FakeNitro};
pub use utility_media::{
    CopyUserID, DeveloperMode, RelationshipNotifier, ServerInfo, SpotifyControls, VoiceMessages,
};

/// Registers all 26 built-in Pyra Rust plugins into the given `PyraRuntime`.
pub fn register_all_builtin_plugins(runtime: &mut PyraRuntime) -> Result<(), CoreError> {
    runtime.register_plugin(Box::new(ReadAllMessagesButton::default()))?;
    runtime.register_plugin(Box::new(SilentTyping::default()))?;
    runtime.register_plugin(Box::new(Translate))?;
    runtime.register_plugin(Box::new(MessageLogger::default()))?;
    runtime.register_plugin(Box::new(ClearURLs::default()))?;
    runtime.register_plugin(Box::new(RevealAllSpoilers::default()))?;
    runtime.register_plugin(Box::new(QuickDelete))?;
    runtime.register_plugin(Box::new(TimestampFormat))?;

    runtime.register_plugin(Box::new(CustomRPC))?;
    runtime.register_plugin(Box::new(DoNotTrack::default()))?;
    runtime.register_plugin(Box::new(FakeNitro::default()))?;
    runtime.register_plugin(Box::new(AutoIdle::default()))?;
    runtime.register_plugin(Box::new(AccountSwitcher::default()))?;

    runtime.register_plugin(Box::new(ShowHiddenChannels::default()))?;
    runtime.register_plugin(Box::new(AlwaysAnimate))?;
    runtime.register_plugin(Box::new(BetterFolders))?;
    runtime.register_plugin(Box::new(TypingIndicators::default()))?;
    runtime.register_plugin(Box::new(MemberCount::default()))?;
    runtime.register_plugin(Box::new(PinDMs::default()))?;
    runtime.register_plugin(Box::new(ImageZoom))?;

    runtime.register_plugin(Box::new(CopyUserID))?;
    runtime.register_plugin(Box::new(DeveloperMode))?;
    runtime.register_plugin(Box::new(RelationshipNotifier))?;
    runtime.register_plugin(Box::new(ServerInfo::default()))?;
    runtime.register_plugin(Box::new(SpotifyControls::default()))?;
    runtime.register_plugin(Box::new(VoiceMessages))?;

    Ok(())
}
