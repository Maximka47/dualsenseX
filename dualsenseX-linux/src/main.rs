mod protocol;
mod udp_listener;
mod controller;
mod controller_input;
mod ui;

use controller::Controller;
use controller_input::ControllerInputState;
use gtk4::prelude::*;
use gtk4::Application;
use std::sync::Arc;
use tokio::sync::{watch, RwLock};
use tokio::time::Duration;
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

    let device_state = Arc::new(RwLock::new(device.clone()));
    let (device_tx, device_rx) = watch::channel(device.clone());
    let (input_tx, input_rx) = watch::channel(ControllerInputState::default());
    let ctrl = Controller::new(device_state.clone());
    let (listener, rx) = udp_listener::UdpListener::new(6969);
    let rx2 = listener.tx_handle();

    // controller_input::spawn_monitor(input_tx);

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

    {
        let device_state = device_state.clone();
        let device_tx = device_tx.clone();
        tokio::spawn(async move {
            loop {
                tokio::time::sleep(Duration::from_secs(3)).await;
                let detected = controller::detect_device().await;
                let mut state = device_state.write().await;
                if *state != detected {
                    *state = detected.clone();
                    let _ = device_tx.send(detected.clone());
                }
            }
        });
    }

    // GTK must run on main thread
    let app = Application::builder()
        .application_id("com.dualsense.linux")
        .build();

    app.connect_activate(move |app| {
        ui::build_ui(app, rx2.subscribe(), device_rx.clone(), input_rx.clone());
    });

    app.run();
    Ok(())
}