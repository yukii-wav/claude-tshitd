// Sin ventana de consola en Windows (modo release)
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use tauri::{
    menu::{Menu, MenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    webview::NewWindowResponse,
    AppHandle, Manager, WebviewUrl, WebviewWindowBuilder, WindowEvent,
};

fn mostrar(app: &AppHandle) {
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.show();
        let _ = w.unminimize();
        let _ = w.set_focus();
    }
}

fn main() {
    tauri::Builder::default()
        // Evita abrir dos copias (y gastar el doble de memoria)
        .plugin(tauri_plugin_single_instance::init(|app, _, _| mostrar(app)))
        .setup(|app| {
            let url: tauri::Url = "https://discord.com/app".parse()?;
            WebviewWindowBuilder::new(app, "main", WebviewUrl::External(url))
                .title("Cliente Ligero")
                .inner_size(1200.0, 750.0)
                // Permite arrastrar archivos al chat
                .disable_drag_drop_handler()
                // Los enlaces externos se abren en tu navegador
                .on_new_window(|url, _| {
                    if matches!(url.scheme(), "http" | "https") {
                        let _ = open::that_detached(url.as_str());
                    }
                    NewWindowResponse::Deny
                })
                .build()?;

            let ver = MenuItem::with_id(app, "ver", "Mostrar", true, None::<&str>)?;
            let salir = MenuItem::with_id(app, "salir", "Salir", true, None::<&str>)?;
            let menu = Menu::with_items(app, &[&ver, &salir])?;

            TrayIconBuilder::new()
                .icon(app.default_window_icon().unwrap().clone())
                .menu(&menu)
                .show_menu_on_left_click(false)
                .on_menu_event(|app, e| match e.id.as_ref() {
                    "ver" => mostrar(app),
                    "salir" => app.exit(0),
                    _ => {}
                })
                .on_tray_icon_event(|tray, e| {
                    if let TrayIconEvent::Click {
                        button: MouseButton::Left,
                        button_state: MouseButtonState::Up,
                        ..
                    } = e
                    {
                        mostrar(tray.app_handle());
                    }
                })
                .build(app)?;
            Ok(())
        })
        // Cerrar la ventana la manda a la bandeja
        .on_window_event(|window, event| {
            if let WindowEvent::CloseRequested { api, .. } = event {
                api.prevent_close();
                let _ = window.hide();
            }
        })
        .run(tauri::generate_context!())
        .expect("no se pudo iniciar la aplicación");
}
