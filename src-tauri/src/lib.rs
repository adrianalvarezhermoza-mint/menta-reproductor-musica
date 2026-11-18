use tauri::{WebviewUrl, WebviewWindowBuilder};

// En la app compilada, el frontend se sirve desde http://localhost en lugar de
// tauri://localhost: el reproductor insertado de YouTube exige un origen HTTP
// con Referer y rechaza el esquema personalizado (error 153).
const LOCALHOST_PORT: u16 = 41237;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
  let mut builder = tauri::Builder::default();
  if !cfg!(debug_assertions) {
    builder = builder.plugin(tauri_plugin_localhost::Builder::new(LOCALHOST_PORT).build());
  }

  builder
    .setup(|app| {
      // La ventana se declara en tauri.conf.json ("create": false) y se crea
      // aquí para poder cambiar su URL solo en la versión compilada.
      let mut config = app.config().app.windows[0].clone();
      if !cfg!(debug_assertions) {
        let url = format!("http://localhost:{LOCALHOST_PORT}").parse().expect("URL válida");
        config.url = WebviewUrl::External(url);
      }
      WebviewWindowBuilder::from_config(app.handle(), &config)?.build()?;
      Ok(())
    })
    .run(tauri::generate_context!())
    .expect("error al iniciar Menta");
}
