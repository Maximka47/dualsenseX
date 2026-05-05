mod protocol;
mod udp_listener;
mod controller;
mod ui;

use controller::Controller;
use gtk4::prelude::*;
use gtk4::Application;
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env()
            .add_directive(tracing::Level::DEBUG.into()))
        .init();

    let device = controller::detect_device().await;

    if device.is_none() {
        tracing::warn!("No controller detected, trigger effects will be skipped");
    }

    let ctrl = Controller::new(device.clone());
    let (listener, rx) = udp_listener::UdpListener::new(6969);
    let rx2 = listener.tx_handle();

    tokio::spawn(async move {
        listener.run().await.expect("listener failed");
    });

    // controller loop
    tokio::spawn(async move {
        let mut rx = rx;
        loop {
            match rx.recv().await {
                Ok(mut packet) => {
                    // drain any backed up packets, keep only the latest
                    while let Ok(newer) = rx.try_recv() {
                        packet = newer;
                    }
                    for instruction in &packet.instructions {
                        ctrl.handle_instruction(instruction).await;
                    }
                }
                Err(tokio::sync::broadcast::error::RecvError::Lagged(_)) => {
                    // just continue, we'll get the next one
                }
                Err(e) => {
                    tracing::error!("Channel error: {}", e);
                }
            }
        }
    });

    // GTK must run on main thread
    let app = Application::builder()
        .application_id("com.dualsense.linux")
        .build();

    let device_clone = device.clone();
    app.connect_activate(move |app| {
        ui::build_ui(app, rx2.subscribe(), device_clone.clone());
    });

    app.run();
    Ok(())
}