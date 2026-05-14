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
        .default_width(1000)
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

    // --- Two-column body ---
    let body = GtkBox::new(Orientation::Horizontal, 0);
    body.set_vexpand(true);

    // ── LEFT PANEL: controller info ──
    let left_panel = GtkBox::new(Orientation::Vertical, 6);
    left_panel.set_margin_top(12);
    left_panel.set_margin_bottom(12);
    left_panel.set_margin_start(16);
    left_panel.set_margin_end(16);
    left_panel.set_width_request(240);

    let info_heading = Label::new(Some("Controller"));
    info_heading.add_css_class("heading");
    info_heading.set_halign(gtk4::Align::Start);

    let device_label = Label::new(Some(&format!(
        "{}",
        device_rx.borrow().as_deref().unwrap_or("Not detected")
    )));
    device_label.set_halign(gtk4::Align::Start);

    let connected = device_rx.borrow().is_some();
    let status_label = Label::new(None);
    status_label.set_halign(gtk4::Align::Start);
    if connected {
        status_label.set_text("● Connected");
        status_label.add_css_class("success");
    } else {
        status_label.set_text("● Not connected");
        status_label.add_css_class("error");
    }

    let port_label = Label::new(Some("Port: 6969"));
    port_label.set_halign(gtk4::Align::Start);

    left_panel.append(&info_heading);
    left_panel.append(&status_label);
    left_panel.append(&device_label);
    left_panel.append(&Separator::new(Orientation::Horizontal));
    left_panel.append(&port_label);

    body.append(&left_panel);
    body.append(&Separator::new(Orientation::Vertical));

    // ── RIGHT PANEL: packet log ──
    let right_panel = GtkBox::new(Orientation::Vertical, 0);
    right_panel.set_hexpand(true);
    right_panel.set_vexpand(true);

    let log_header = Label::new(Some("Packet Log"));
    log_header.add_css_class("heading");
    log_header.set_halign(gtk4::Align::Start);
    log_header.set_margin_top(12);
    log_header.set_margin_bottom(6);
    log_header.set_margin_start(12);
    right_panel.append(&log_header);

    let list_box = ListBox::new();
    list_box.set_selection_mode(gtk4::SelectionMode::None);

    let scrolled = ScrolledWindow::builder()
        .child(&list_box)
        .vexpand(true)
        .margin_top(4)
        .margin_bottom(4)
        .margin_start(8)
        .margin_end(8)
        .build();
    right_panel.append(&scrolled);

    let clear_btn = Button::with_label("Clear Log");
    clear_btn.set_margin_top(8);
    clear_btn.set_margin_bottom(12);
    clear_btn.set_margin_start(12);
    clear_btn.set_margin_end(12);
    clear_btn.connect_clicked(clone!(#[weak] list_box, move |_| {
        while let Some(child) = list_box.first_child() {
            list_box.remove(&child);
        }
    }));
    right_panel.append(&clear_btn);

    body.append(&right_panel);
    root.append(&body);

    window.set_child(Some(&root));
    window.present();

    // --- Update controller connection label ---
    let device_label_clone = device_label.clone();
    let status_label_clone = status_label.clone();
    glib::spawn_future_local(async move {
        loop {
            if device_rx.changed().await.is_err() {
                break;
            }
            let device = device_rx.borrow().clone();
            let connected = device.is_some();
            let text = format!(
                "{}",
                device.as_deref().unwrap_or("Not detected")
            );
            device_label_clone.set_text(&text);

            if connected {
                status_label_clone.set_text("● Connected");
                status_label_clone.remove_css_class("error");
                status_label_clone.add_css_class("success");
            } else {
                status_label_clone.set_text("● Not connected");
                status_label_clone.remove_css_class("success");
                status_label_clone.add_css_class("error");
            }
        }
    });

    // --- Update live input state labels ---
    // let trigger_status_clone = trigger_status.clone();
    // let stick_status_clone = stick_status.clone();
    // let buttons_status_clone = buttons_status.clone();
    // glib::spawn_future_local(async move {
    //     while input_rx.changed().await.is_ok() {
    //         let state = input_rx.borrow().clone();

    //         let left_trigger_text = state
    //             .left_trigger
    //             .map(|v| v.to_string())
    //             .unwrap_or_else(|| "unknown".into());
    //         let right_trigger_text = state
    //             .right_trigger
    //             .map(|v| v.to_string())
    //             .unwrap_or_else(|| "unknown".into());
    //         trigger_status_clone.set_text(&format!(
    //             "Triggers: L2={}  R2={}",
    //             left_trigger_text,
    //             right_trigger_text,
    //         ));

    //         let left_stick_text = state
    //             .left_stick
    //             .map(|(x, y)| format!("({},{})", x, y))
    //             .unwrap_or_else(|| "unknown".into());
    //         let right_stick_text = state
    //             .right_stick
    //             .map(|(x, y)| format!("({},{})", x, y))
    //             .unwrap_or_else(|| "unknown".into());
    //         stick_status_clone.set_text(&format!(
    //             "Sticks: left={}  right={}",
    //             left_stick_text,
    //             right_stick_text,
    //         ));

    //         let button_text = |value: Option<bool>| match value {
    //             Some(true) => String::from("down"),
    //             Some(false) => String::from("up"),
    //             None => String::from("unknown"),
    //         };
    //         buttons_status_clone.set_text(&format!(
    //             "Buttons: cross={}  circle={}  square={}  triangle={}  l1={}  r1={}",
    //             button_text(state.cross),
    //             button_text(state.circle),
    //             button_text(state.square),
    //             button_text(state.triangle),
    //             button_text(state.l1),
    //             button_text(state.r1),
    //         ));
    //     }
    // });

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