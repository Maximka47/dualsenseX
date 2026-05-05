use tokio::net::UdpSocket;
use tokio::sync::broadcast;
use crate::protocol::dsx::DsxPacket;

pub struct UdpListener {
    port: u16,
    tx: broadcast::Sender<DsxPacket>,
}

impl UdpListener {
    pub fn new(port: u16) -> (Self, broadcast::Receiver<DsxPacket>) {
        let (tx, rx) = broadcast::channel(4);
        (Self { port, tx }, rx)
    }

    pub async fn run(self) -> anyhow::Result<()> {
        let socket = UdpSocket::bind(format!("0.0.0.0:{}", self.port)).await?;
        tracing::info!("Listening for DSX packets on port {}", self.port);

        let mut buf = vec![0u8; 4096];
        loop {
            let (len, peer) = socket.recv_from(&mut buf).await?;
            let raw = &buf[..len];

            match serde_json::from_slice::<DsxPacket>(raw) {
                Ok(packet) => {
                    tracing::debug!(
                        "Packet from {}: {} instructions",
                        peer,
                        packet.instructions.len()
                    );
                    let _ = self.tx.send(packet);
                }
                Err(e) => {
                    tracing::warn!("Failed to parse packet from {}: {}", peer, e);
                    tracing::debug!("Raw: {:?}", String::from_utf8_lossy(raw));
                }
            }
        }
    }

    pub fn tx_handle(&self) -> tokio::sync::broadcast::Sender<DsxPacket> {
        self.tx.clone()
    }
}