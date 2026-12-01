use std::time::Duration;

use tokio::io::AsyncWriteExt;
use tokio::net::TcpStream;

/// Envia bytes ESC/POS directamente a una impresora de red por TCP (ej. 192.168.1.50:9100).
pub async fn send_tcp(host: &str, port: u16, payload: &[u8]) -> Result<(), String> {
    let addr = format!("{}:{}", host.trim(), port);
    let mut stream = tokio::time::timeout(Duration::from_secs(5), TcpStream::connect(&addr))
        .await
        .map_err(|_| format!("Tiempo de espera agotado al conectar con {addr}."))?
        .map_err(|err| format!("No se pudo conectar con la impresora en {addr}: {err}"))?;

    tokio::time::timeout(Duration::from_secs(6), stream.write_all(payload))
        .await
        .map_err(|_| format!("Tiempo de espera agotado al enviar datos a {addr}."))?
        .map_err(|err| format!("Error al enviar datos a {addr}: {err}"))?;

    let _ = stream.flush().await;
    let _ = stream.shutdown().await;
    Ok(())
}

/// Envia bytes ESC/POS crudos (RAW) a una impresora local instalada en Windows.
pub async fn send_local_raw(
    printer_name: &str,
    doc_name: &str,
    payload: Vec<u8>,
) -> Result<(), String> {
    let printer = printer_name.trim().to_string();
    let doc = doc_name.trim().to_string();
    tokio::task::spawn_blocking(move || send_local_raw_blocking(&printer, &doc, &payload))
        .await
        .map_err(|err| format!("Error interno al ejecutar impresion local: {err}"))?
}

/// Lista las impresoras locales instaladas en Windows.
pub fn list_local_windows_printers() -> Vec<String> {
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        let output = std::process::Command::new("powershell")
            .creation_flags(CREATE_NO_WINDOW)
            .args([
                "-NoProfile",
                "-Command",
                "Get-Printer | Select-Object -ExpandProperty Name",
            ])
            .output();
        match output {
            Ok(out) if out.status.success() => String::from_utf8_lossy(&out.stdout)
                .lines()
                .map(str::trim)
                .filter(|line| !line.is_empty())
                .map(str::to_string)
                .collect(),
            _ => Vec::new(),
        }
    }
    #[cfg(not(target_os = "windows"))]
    {
        Vec::new()
    }
}

#[cfg(target_os = "windows")]
fn send_local_raw_blocking(
    printer_name: &str,
    doc_name: &str,
    payload: &[u8],
) -> Result<(), String> {
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;
    use std::ptr;

    #[repr(C)]
    struct DocInfo1W {
        p_doc_name: *const u16,
        p_output_file: *const u16,
        p_datatype: *const u16,
    }

    #[link(name = "winspool")]
    extern "system" {
        fn OpenPrinterW(
            p_printer_name: *const u16,
            ph_printer: *mut *mut std::ffi::c_void,
            p_default: *const std::ffi::c_void,
        ) -> i32;
        fn StartDocPrinterW(
            h_printer: *mut std::ffi::c_void,
            level: u32,
            p_doc_info: *const DocInfo1W,
        ) -> u32;
        fn StartPagePrinter(h_printer: *mut std::ffi::c_void) -> i32;
        fn WritePrinter(
            h_printer: *mut std::ffi::c_void,
            p_buf: *const u8,
            cb_buf: u32,
            pc_written: *mut u32,
        ) -> i32;
        fn EndPagePrinter(h_printer: *mut std::ffi::c_void) -> i32;
        fn EndDocPrinter(h_printer: *mut std::ffi::c_void) -> i32;
        fn ClosePrinter(h_printer: *mut std::ffi::c_void) -> i32;
    }

    fn wide(s: &str) -> Vec<u16> {
        OsStr::new(s).encode_wide().chain(std::iter::once(0)).collect()
    }

    if printer_name.is_empty() {
        return Err("Debe indicar el nombre exacto de la impresora de Windows.".into());
    }

    let w_printer = wide(printer_name);
    let w_doc = wide(if doc_name.is_empty() {
        "Pase Consumible"
    } else {
        doc_name
    });
    let w_datatype = wide("RAW");

    let mut handle: *mut std::ffi::c_void = ptr::null_mut();
    // SAFETY: llamada FFI estandar a winspool.drv con punteros UTF-16 validos terminados en NUL.
    let opened = unsafe { OpenPrinterW(w_printer.as_ptr(), &mut handle, ptr::null()) };
    if opened == 0 || handle.is_null() {
        return Err(format!(
            "No se pudo abrir la impresora de Windows '{printer_name}'. Verifique que el nombre sea exacto y este encendida."
        ));
    }

    let doc_info = DocInfo1W {
        p_doc_name: w_doc.as_ptr(),
        p_output_file: ptr::null(),
        p_datatype: w_datatype.as_ptr(),
    };

    let result = (|| {
        let job_id = unsafe { StartDocPrinterW(handle, 1, &doc_info) };
        if job_id == 0 {
            return Err(format!(
                "Windows rechazo iniciar el trabajo RAW en '{printer_name}'."
            ));
        }

        let page_ok = unsafe { StartPagePrinter(handle) };
        if page_ok == 0 {
            unsafe {
                EndDocPrinter(handle);
            }
            return Err(format!(
                "No se pudo iniciar la pagina en la impresora '{printer_name}'."
            ));
        }

        let mut written: u32 = 0;
        let write_ok = unsafe {
            WritePrinter(
                handle,
                payload.as_ptr(),
                payload.len() as u32,
                &mut written,
            )
        };

        unsafe {
            EndPagePrinter(handle);
            EndDocPrinter(handle);
        }

        if write_ok == 0 || (written as usize) < payload.len() {
            return Err(format!(
                "No se pudieron escribir todos los bytes en '{printer_name}' ({written}/{}).",
                payload.len()
            ));
        }
        Ok(())
    })();

    unsafe {
        ClosePrinter(handle);
    }
    result
}

#[cfg(not(target_os = "windows"))]
fn send_local_raw_blocking(
    _printer_name: &str,
    _doc_name: &str,
    _payload: &[u8],
) -> Result<(), String> {
    Err("La impresion local RAW por spooler de Windows solo esta disponible en equipos Windows. Use modo Agente Puente o Red (IP:Puerto).".into())
}
