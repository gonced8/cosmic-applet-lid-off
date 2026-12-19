// Applet COSMIC estilo "Caffeine": um clique no ícone bloqueia
// a suspensão ao fechar a tampa, o sleep e o idle (via systemd-logind).
// O bloqueio é um file descriptor guardado pelo próprio applet:
// fechá-lo (outro clique, ou o applet terminar) liberta-o.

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

async fn take_inhibitor() -> Result<Arc<OwnedFd>, String> {
    let conn = zbus::Connection::system().await.map_err(|e| e.to_string())?;
    let proxy = Login1ManagerProxy::new(&conn)
        .await
        .map_err(|e| e.to_string())?;
    let fd = proxy
        .inhibit(WHAT, "lid-off applet", "lid-suspend off", "block")
        .await
        .map_err(|e| e.to_string())?;
    Ok(Arc::new(fd.into()))
}

struct Applet {
    core: Core,
    inhibitor: Option<Arc<OwnedFd>>,
    pending: bool,
}

#[derive(Clone, Debug)]
enum Message {
    Toggle,
    Inhibited(Result<Arc<OwnedFd>, String>),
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
                if self.inhibitor.take().is_some() {
                    // Largar o fd liberta o bloqueio.
                    tracing::info!("bloqueio desligado");
                } else if !self.pending {
                    self.pending = true;
                    return Task::perform(take_inhibitor(), |r| {
                        cosmic::Action::App(Message::Inhibited(r))
                    });
                }
            }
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
