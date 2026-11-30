slint::include_modules!();

#[cfg(target_os = "android")]
#[no_mangle]
fn android_main(app: slint::android::AndroidApp) {
    slint::android::init(app).expect("Failed to initialize Slint Android backend");

    let ui = AppWindow::new().expect("Failed to create AppWindow");
    let ui_handle = ui.as_weak();

    ui.on_request_increase_value(move || {
        if let Some(ui) = ui_handle.upgrade() {
            ui.set_counter(ui.get_counter() + 1);
        }
    });

    ui.run().expect("Failed to run Slint event loop");
}
