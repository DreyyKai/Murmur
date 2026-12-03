// Linux (Ubuntu) permission checks + Settings deep-links, used by the first-run
// onboarding flow.
//
// On Linux desktop, standard applications access audio inputs directly through
// ALSA / PulseAudio / PipeWire without macOS-style TCC dialogs. Accessibility
// grants are likewise not enforced via TCC.

use cpal::traits::HostTrait;

/// On Linux, Accessibility (synthetic input / global key monitoring) does not
/// require macOS TCC authorization, so this always reports true.
pub fn accessibility_granted() -> bool {
    true
}

/// Microphone status: 3 = authorized/available, 2 = no input device available.
pub fn microphone_status() -> i64 {
    let host = cpal::default_host();
    match host.default_input_device() {
        Some(_) => 3,
        None => 2,
    }
}

/// Request microphone access on Linux. Audio devices are directly accessible;
/// this checks that a functioning default audio input device exists.
pub fn request_microphone_access() -> i64 {
    microphone_status()
}

/// Open Ubuntu Accessibility / Universal Access settings.
pub fn open_accessibility_settings() {
    let _ = std::process::Command::new("gnome-control-center")
        .arg("universal-access")
        .spawn()
        .or_else(|_| std::process::Command::new("xdg-open").arg("settings:").spawn());
}

/// Open Ubuntu Sound / Microphone settings.
pub fn open_microphone_settings() {
    let _ = std::process::Command::new("gnome-control-center")
        .arg("sound")
        .spawn()
        .or_else(|_| std::process::Command::new("pavucontrol").spawn())
        .or_else(|_| std::process::Command::new("xdg-open").arg("settings:").spawn());
}
