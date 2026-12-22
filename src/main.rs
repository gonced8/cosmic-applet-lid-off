// Applet COSMIC estilo "Caffeine": um clique no ícone bloqueia
// a suspensão ao fechar a tampa, o sleep e o idle (via systemd-logind)
// e o desligar do ecrã (via org.freedesktop.ScreenSaver, que o
// cosmic-idle respeita).
// Os dois bloqueios pertencem ao processo do applet: outro clique
// liberta-os, e se o applet terminar o logind e o cosmic-idle
// libertam-nos sozinhos.

use std::{os::fd::OwnedFd, sync::Arc};

use cosmic::{
    Element, Task,
    app::{self, Core},
    iced::window::Id,
};

const ID: &str = "dev.local.CosmicAppletLidOff";
const ICON_ON: &str = "dev.local.CosmicAppletLidOff.On-symbolic";
const ICON_OFF: &str = "dev.local.CosmicAppletLidOff.Off-symbolic";
const WHAT: &str = "handle-lid-switch:sleep:idle";

#[zbus::proxy(
    interface = "org.freedesktop.login1.Manager",
    default_service = "org.freedesktop.login1",
    default_path = "/org/freedesktop/login1"
)]
trait Login1Manager {
    fn inhibit(
        &self,
        what: &str,
        who: &str,
        why: &str,
        mode: &str,
    ) -> zbus::Result<zbus::zvariant::OwnedFd>;
}

#[zbus::proxy(
    interface = "org.freedesktop.ScreenSaver",
    default_service = "org.freedesktop.ScreenSaver",
    default_path = "/org/freedesktop/ScreenSaver"
)]
trait ScreenSaver {
    fn inhibit(&self, application_name: &str, reason: &str) -> zbus::Result<u32>;
    fn un_inhibit(&self, cookie: u32) -> zbus::Result<()>;
}

#[derive(Debug)]
struct Inhibitor {
    /// Bloqueio do logind: largar o fd liberta-o.
    _logind: OwnedFd,
    /// Ligação ao bus de sessão onde foi pedido o bloqueio do ecrã
    /// (None se o serviço ScreenSaver não estiver disponível).
    screensaver: Option<(zbus::Connection, u32)>,
}

async fn take_inhibitor() -> Result<Arc<Inhibitor>, String> {
    let conn = zbus::Connection::system().await.map_err(|e| e.to_string())?;
    let proxy = Login1ManagerProxy::new(&conn)
        .await
        .map_err(|e| e.to_string())?;
    let fd = proxy
        .inhibit(WHAT, "lid-off applet", "lid-suspend off", "block")
        .await
        .map_err(|e| e.to_string())?;

    let screensaver = match take_screensaver().await {
        Ok(s) => Some(s),
        Err(err) => {
            tracing::error!("falhou o Inhibit do ScreenSaver (o ecrã pode desligar-se): {err}");
            None
        }
    };

    Ok(Arc::new(Inhibitor {
        _logind: fd.into(),
        screensaver,
    }))
}

async fn take_screensaver() -> zbus::Result<(zbus::Connection, u32)> {
    let conn = zbus::Connection::session().await?;
    let cookie = ScreenSaverProxy::new(&conn)
        .await?
        .inhibit("lid-off applet", "lid-suspend off")
        .await?;
    Ok((conn, cookie))
}

async fn release_inhibitor(inhibitor: Arc<Inhibitor>) {
    if let Some((conn, cookie)) = &inhibitor.screensaver {
        let result = async { ScreenSaverProxy::new(conn).await?.un_inhibit(*cookie).await }.await;
        if let Err(err) = result {
            tracing::error!("falhou o UnInhibit do ScreenSaver: {err}");
        }
    }
    // Ao sair daqui o Arc é largado: o fd do logind fecha e a ligação
    // de sessão termina.
}

struct Applet {
    core: Core,
    inhibitor: Option<Arc<Inhibitor>>,
    pending: bool,
}

#[derive(Clone, Debug)]
enum Message {
    Toggle,
    Inhibited(Result<Arc<Inhibitor>, String>),
    Released,
}

impl cosmic::Application for Applet {
    type Executor = cosmic::SingleThreadExecutor;
    type Flags = ();
    type Message = Message;
    const APP_ID: &'static str = ID;

    fn core(&self) -> &Core {
        &self.core
    }

    fn core_mut(&mut self) -> &mut Core {
        &mut self.core
    }

    fn init(core: Core, _flags: ()) -> (Self, app::Task<Message>) {
        (
            Self {
                core,
                inhibitor: None,
                pending: false,
            },
            Task::none(),
        )
    }

    fn update(&mut self, message: Message) -> app::Task<Message> {
        match message {
            Message::Toggle => {
                if let Some(inhibitor) = self.inhibitor.take() {
                    tracing::info!("bloqueio desligado");
                    return Task::perform(release_inhibitor(inhibitor), |_| {
                        cosmic::Action::App(Message::Released)
                    });
                } else if !self.pending {
                    self.pending = true;
                    return Task::perform(take_inhibitor(), |r| {
                        cosmic::Action::App(Message::Inhibited(r))
                    });
                }
            }
            Message::Released => {}
            Message::Inhibited(result) => {
                self.pending = false;
                match result {
                    Ok(fd) => {
                        tracing::info!("bloqueio ligado ({WHAT})");
                        self.inhibitor = Some(fd);
                    }
                    Err(err) => tracing::error!("falhou o Inhibit do logind: {err}"),
                }
            }
        }
        Task::none()
    }

    fn view(&self) -> Element<'_, Message> {
        let icon = if self.inhibitor.is_some() {
            ICON_ON
        } else {
            ICON_OFF
        };
        self.core
            .applet
            .autosize_window(self.core.applet.icon_button(icon).on_press(Message::Toggle))
            .into()
    }

    fn view_window(&self, _id: Id) -> Element<'_, Message> {
        cosmic::widget::text("").into()
    }

    fn style(&self) -> Option<cosmic::iced::theme::Style> {
        Some(cosmic::applet::style())
    }
}

fn main() -> cosmic::iced::Result {
    tracing_subscriber::fmt::init();
    cosmic::applet::run::<Applet>(())
}
