//! Background thread that talks to the Windows System Media Transport Controls (SMTC).

use std::sync::{mpsc, Arc, Mutex};

#[derive(Default, Clone)]
pub struct MediaState {
    pub has_session: bool,
    pub title: String,
    pub artist: String,
    pub playing: bool,
}

#[derive(Clone, Copy)]
pub enum Cmd {
    Toggle,
    Next,
    Prev,
}

pub fn spawn(ctx: eframe::egui::Context) -> (Arc<Mutex<MediaState>>, mpsc::Sender<Cmd>) {
    let state = Arc::new(Mutex::new(MediaState::default()));
    let (tx, rx) = mpsc::channel();

    #[cfg(windows)]
    {
        let state = state.clone();
        std::thread::spawn(move || {
            let _ = imp::run(state, rx, ctx);
        });
    }
    #[cfg(not(windows))]
    {
        let _ = (&ctx, rx);
    }

    (state, tx)
}

#[cfg(windows)]
mod imp {
    use super::*;
    use std::time::Duration;
    use windows::Media::Control::{
        GlobalSystemMediaTransportControlsSession as Session,
        GlobalSystemMediaTransportControlsSessionManager as Manager,
        GlobalSystemMediaTransportControlsSessionPlaybackStatus as Status,
    };
    use windows::Win32::System::WinRT::{RoInitialize, RO_INIT_MULTITHREADED};

    fn read(s: &Session) -> windows::core::Result<MediaState> {
        let props = s.TryGetMediaPropertiesAsync()?.get()?;
        let playing = s.GetPlaybackInfo()?.PlaybackStatus()? == Status::Playing;
        Ok(MediaState {
            has_session: true,
            title: props.Title()?.to_string(),
            artist: props.Artist()?.to_string(),
            playing,
        })
    }

    pub fn run(
        state: Arc<Mutex<MediaState>>,
        rx: mpsc::Receiver<Cmd>,
        ctx: eframe::egui::Context,
    ) -> windows::core::Result<()> {
        unsafe {
            let _ = RoInitialize(RO_INIT_MULTITHREADED);
        }
        let mgr = Manager::RequestAsync()?.get()?;

        loop {
            // Wait for a command, or time out and just refresh.
            let cmd = rx.recv_timeout(Duration::from_millis(750)).ok();
            let session = mgr.GetCurrentSession().ok();

            if let (Some(cmd), Some(s)) = (cmd, &session) {
                let _ = match cmd {
                    Cmd::Toggle => s.TryTogglePlayPauseAsync().and_then(|a| a.get()),
                    Cmd::Next => s.TrySkipNextAsync().and_then(|a| a.get()),
                    Cmd::Prev => s.TrySkipPreviousAsync().and_then(|a| a.get()),
                };
                std::thread::sleep(Duration::from_millis(200));
            }

            let new_state = session
                .as_ref()
                .and_then(|s| read(s).ok())
                .unwrap_or_default();
            *state.lock().unwrap() = new_state;
            ctx.request_repaint();
        }
    }
}
