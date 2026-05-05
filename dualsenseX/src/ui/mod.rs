use async_channel;
use gtk4::prelude::*;
use gtk4::{
    Application, ApplicationWindow, Box as GtkBox, Button, Label, ListBox,
    ListBoxRow, Orientation, ScrolledWindow, Separator, Switch,
};
use glib::clone;
use tokio::sync::{broadcast, watch};
use crate::controller_input::ControllerInputState;
use crate::protocol::dsx::DsxPacket;

pub fn build_ui(
    app: &Application,
    mut rx: broadcast::Receiver<DsxPacket>,
    mut device_rx: watch::Receiver<Option<String>>,
    mut input_rx: watch::Receiver<ControllerInputState>,
) {
    let window = ApplicationWindow::builder()
        .application(app)
        .title("DualSense Linux")
        .default_width(480)
        .default_height(600)
        .build();

    let root = GtkBox::new(Orientation::Vertical, 0);

    // --- Header ---
    let header = GtkBox::new(Orientation::Horizontal, 12);
    header.set_margin_top(16);
    header.set_margin_bottom(16);
    header.set_margin_start(16);
    header.set_margin_end(16);

    let title = Label::new(Some("DualSense Linux"));
    title.add_css_class("title-1");
    title.set_hexpand(true);
    title.set_halign(gtk4::Align::Start);

    let active_switch = Switch::new();
    active_switch.set_active(true);
    active_switch.set_valign(gtk4::Align::Center);

    header.append(&title);
    header.append(&active_switch);
    root.append(&header);
    root.append(&Separator::new(Orientation::Horizontal));

    // --- Controller info ---
    let info_box = GtkBox::new(Orientation::Vertical, 6);
    info_box.set_margin_top(12);
    info_box.set_margin_bottom(12);
    info_box.set_margin_start(16);
    info_box.set_margin_end(16);

    let device_label = Label::new(Some(&format!(
        "Controller: {}",
        device_rx.borrow().as_deref().unwrap_or("Not detected")
    )));
    device_label.set_halign(gtk4::Align::Start);

    let port_label = Label::new(Some("Listening on port: 6969"));
    port_label.set_halign(gtk4::Align::Start);

    let trigger_status = Label::new(Some("Triggers: L2=unknown  R2=unknown"));
    trigger_status.set_halign(gtk4::Align::Start);

    let stick_status = Label::new(Some("Sticks: left=unknown  right=unknown"));
    stick_status.set_halign(gtk4::Align::Start);

    let buttons_status = Label::new(Some(
        "Buttons: cross=unknown  circle=unknown  square=unknown  triangle=unknown  l1=unknown  r1=unknown"
    ));
    buttons_status.set_halign(gtk4::Align::Start);

    info_box.append(&device_label);
    info_box.append(&port_label);
    info_box.append(&trigger_status);
    info_box.append(&stick_status);
    info_box.append(&buttons_status);
    root.append(&info_box);
    root.append(&Separator::new(Orientation::Horizontal));

    // --- Packet log ---
    let log_header = Label::new(Some("Packet Log"));
    log_header.add_css_class("heading");
    log_header.set_halign(gtk4::Align::Start);
    log_header.set_margin_top(12);
    log_header.set_margin_start(16);
    root.append(&log_header);

    let list_box = ListBox::new();
    list_box.set_selection_mode(gtk4::SelectionMode::None);

    let scrolled = ScrolledWindow::builder()
        .child(&list_box)
        .vexpand(true)
        .margin_top(8)
        .margin_bottom(8)
        .margin_start(8)
        .margin_end(8)
        .build();

    root.append(&scrolled);

    // --- Clear button ---
    let clear_btn = Button::with_label("Clear Log");
    clear_btn.set_margin_bottom(12);
    clear_btn.set_margin_start(16);
    clear_btn.set_margin_end(16);
    clear_btn.connect_clicked(clone!(#[weak] list_box, move |_| {
        while let Some(child) = list_box.first_child() {
            list_box.remove(&child);
        }
    }));
    root.append(&clear_btn);

    window.set_child(Some(&root));
    window.present();

    // --- Update controller connection label ---
    let device_label_clone = device_label.clone();
    glib::spawn_future_local(async move {
        loop {
            if device_rx.changed().await.is_err() {
                break;
            }
            let device = device_rx.borrow().clone();
            let text = format!(
                "Controller: {}",
                device.as_deref().unwrap_or("Not detected")
            );
            device_label_clone.set_text(&text);
        }
    });

    // --- Update live input state labels ---
    let trigger_status_clone = trigger_status.clone();
    let stick_status_clone = stick_status.clone();
    let buttons_status_clone = buttons_status.clone();
    glib::spawn_future_local(async move {
        while input_rx.changed().await.is_ok() {
            let state = input_rx.borrow().clone();

            let left_trigger_text = state
                .left_trigger
                .map(|v| v.to_string())
                .unwrap_or_else(|| "unknown".into());
            let right_trigger_text = state
                .right_trigger
                .map(|v| v.to_string())
                .unwrap_or_else(|| "unknown".into());
            trigger_status_clone.set_text(&format!(
                "Triggers: L2={}  R2={}",
                left_trigger_text,
                right_trigger_text,
            ));

            let left_stick_text = state
                .left_stick
                .map(|(x, y)| format!("({},{})", x, y))
                .unwrap_or_else(|| "unknown".into());
            let right_stick_text = state
                .right_stick
                .map(|(x, y)| format!("({},{})", x, y))
                .unwrap_or_else(|| "unknown".into());
            stick_status_clone.set_text(&format!(
                "Sticks: left={}  right={}",
                left_stick_text,
                right_stick_text,
            ));

            let button_text = |value: Option<bool>| match value {
                Some(true) => String::from("down"),
                Some(false) => String::from("up"),
                None => String::from("unknown"),
            };
            buttons_status_clone.set_text(&format!(
                "Buttons: cross={}  circle={}  square={}  triangle={}  l1={}  r1={}",
                button_text(state.cross),
                button_text(state.circle),
                button_text(state.square),
                button_text(state.triangle),
                button_text(state.l1),
                button_text(state.r1),
            ));
        }
    });

    // --- Receive packets and update log ---
    let (gtx, grx) = async_channel::unbounded::<DsxPacket>();

    tokio::spawn(async move {
        loop {
            match rx.recv().await {
                Ok(packet) => {
                    let _ = gtx.send(packet).await;
                }
                Err(_) => break,
            }
        }
    });

    glib::spawn_future_local(async move {
        while let Ok(packet) = grx.recv().await {
            for instruction in &packet.instructions {
                let text = format!(
                    "type:{} trigger:{:?} mode:{:?} forces:{:?}",
                    instruction.kind,
                    instruction.trigger(),
                    instruction.mode(),
                    instruction.forces(),
                );
                let row = ListBoxRow::new();
                let lbl = Label::new(Some(&text));
                lbl.set_halign(gtk4::Align::Start);
                lbl.set_margin_top(4);
                lbl.set_margin_bottom(4);
                lbl.set_margin_start(8);
                row.set_child(Some(&lbl));
                list_box.insert(&row, 0);
            }
        }
    });
}
