use std::time::Duration;

use axum::body::Bytes;
use axum::extract::ws::{Message, Utf8Bytes, WebSocket};
use futures_util::stream::{SplitSink, SplitStream};
use futures_util::{SinkExt, StreamExt};
use tokio::sync::{mpsc, oneshot};
use tokio::time::{Instant, Interval};

use crate::accounts::{SessionToken, UserAccount};
use crate::rooms::RoomID;
use crate::tables::{ClientMessage, KnownLog, ServerMessage, TableCommand, TableConnection};
use crate::{ApiError, ApplicationState};

pub struct RoomSocket {
    state: ApplicationState,
    room_id: RoomID,
}

struct OpenConnection {
    connection_id: u64,
    table_sender: mpsc::Sender<TableCommand>,
    text_receiver: mpsc::Receiver<Utf8Bytes>,
}

impl RoomSocket {
    pub const MAXIMUM_MESSAGE_IN_BYTES: usize = 128 * 1024;
    const OUTGOING_CAPACITY: usize = 256;
    const SIGN_IN_TIME: Duration = Duration::from_secs(10);
    const PING_INTERVAL: Duration = Duration::from_secs(25);
    const SILENCE_LIMIT: Duration = Duration::from_secs(70);
    const FORBIDDEN_ESCAPE: &'static str = "\\u0000";

    pub fn new(state: ApplicationState, room_id: RoomID) -> RoomSocket {
        RoomSocket { state, room_id }
    }

    pub async fn run(self, web_socket: WebSocket) {
        let (mut sink, mut stream): (SplitSink<WebSocket, Message>, SplitStream<WebSocket>) =
            web_socket.split();
        let first_message: Option<ClientMessage> =
            tokio::time::timeout(RoomSocket::SIGN_IN_TIME, RoomSocket::read(&mut stream))
                .await
                .unwrap_or(None);
        let (session_token, known_log): (String, Option<KnownLog>) = match first_message {
            Some(ClientMessage::SignIn {
                session_token,
                known_log,
            }) => (session_token, known_log),
            _ => {
                RoomSocket::refuse(&mut sink, &ApiError::NotAuthenticated).await;
                return;
            }
        };
        match self
            .connect(&SessionToken::from_text(&session_token), known_log)
            .await
        {
            Ok(open_connection) => RoomSocket::relay(sink, stream, open_connection).await,
            Err(error) => RoomSocket::refuse(&mut sink, &error).await,
        }
    }

    async fn connect(
        &self,
        session_token: &SessionToken,
        known_log: Option<KnownLog>,
    ) -> Result<OpenConnection, ApiError> {
        let account: UserAccount = self
            .state
            .account_service
            .find_by_token(session_token)
            .await?;
        self.state
            .room_service
            .require_member(account.id, self.room_id)
            .await?;
        let table_sender: mpsc::Sender<TableCommand> =
            self.state.table_registry.open(self.room_id).await?;

        let (text_sender, text_receiver): (mpsc::Sender<Utf8Bytes>, mpsc::Receiver<Utf8Bytes>) =
            mpsc::channel(RoomSocket::OUTGOING_CAPACITY);
        let (reply, answer): (
            oneshot::Sender<TableConnection>,
            oneshot::Receiver<TableConnection>,
        ) = oneshot::channel();
        table_sender
            .send(TableCommand::Connect {
                user_id: account.id,
                known_log,
                sender: text_sender,
                reply,
            })
            .await
            .map_err(ApiError::internal)?;
        let table_connection: TableConnection = answer.await.map_err(ApiError::internal)?;
        Ok(OpenConnection {
            connection_id: table_connection.connection_id,
            table_sender,
            text_receiver,
        })
    }

    async fn relay(
        mut sink: SplitSink<WebSocket, Message>,
        mut stream: SplitStream<WebSocket>,
        mut open_connection: OpenConnection,
    ) {
        let mut ping_interval: Interval = tokio::time::interval(RoomSocket::PING_INTERVAL);
        let mut last_heard_at: Instant = Instant::now();
        loop {
            tokio::select! {
                text = open_connection.text_receiver.recv() => {
                    let is_delivered: bool = match text {
                        Some(text) => sink.send(Message::Text(text)).await.is_ok(),
                        None => false,
                    };
                    if !is_delivered {
                        break;
                    }
                }
                incoming = stream.next() => {
                    last_heard_at = Instant::now();
                    let is_open: bool = match incoming {
                        Some(Ok(Message::Text(text))) => {
                            RoomSocket::forward(&text, &open_connection).await
                        }
                        Some(Ok(Message::Close(_))) | Some(Err(_)) | None => false,
                        Some(Ok(_)) => true,
                    };
                    if !is_open {
                        break;
                    }
                }
                _ = ping_interval.tick() => {
                    let is_silent: bool = last_heard_at.elapsed() > RoomSocket::SILENCE_LIMIT;
                    if is_silent || sink.send(Message::Ping(Bytes::new())).await.is_err() {
                        break;
                    }
                }
            }
        }
        sink.close().await.ok();
        open_connection
            .table_sender
            .send(TableCommand::Disconnect {
                connection_id: open_connection.connection_id,
            })
            .await
            .ok();
    }

    async fn forward(text: &str, open_connection: &OpenConnection) -> bool {
        let connection_id: u64 = open_connection.connection_id;
        let command: TableCommand = match RoomSocket::parse(text) {
            Some(ClientMessage::Request {
                request_id,
                request,
            }) => TableCommand::Request {
                connection_id,
                request_id,
                request,
            },
            Some(ClientMessage::Preview {
                request_id,
                preview,
                is_free,
            }) => TableCommand::Preview {
                connection_id,
                request_id,
                preview_request: preview,
                is_free,
            },
            Some(ClientMessage::Point { pointer }) => TableCommand::Point {
                connection_id,
                pointer,
            },
            Some(ClientMessage::SignIn { .. }) | None => return false,
        };
        open_connection.table_sender.send(command).await.is_ok()
    }

    async fn read(stream: &mut SplitStream<WebSocket>) -> Option<ClientMessage> {
        while let Some(Ok(message)) = stream.next().await {
            if let Message::Text(text) = message {
                return RoomSocket::parse(&text);
            }
        }
        None
    }

    fn parse(text: &str) -> Option<ClientMessage> {
        if text.contains(RoomSocket::FORBIDDEN_ESCAPE) {
            return None;
        }
        match serde_json::from_str::<ClientMessage>(text) {
            Ok(client_message) => Some(client_message),
            Err(error) => {
                tracing::debug!(%error, "a client message could not be read");
                None
            }
        }
    }

    async fn refuse(sink: &mut SplitSink<WebSocket, Message>, error: &ApiError) {
        error.report();
        let refusal: ServerMessage = ServerMessage::Refused {
            message: error.to_string(),
        };
        if let Ok(text) = serde_json::to_string(&refusal) {
            sink.send(Message::Text(Utf8Bytes::from(text))).await.ok();
        }
        sink.close().await.ok();
    }
}
