use std::path::Path;

use crate::models::pass::PrintTicket;
use crate::models::printer::Printer;

const LINE_WIDTH: usize = 48;

/// Codifica texto UTF-8 a pagina de codigos CP858 (compatible con CP850 + Euro para acentos y ñ).
fn encode_cp858(text: &str) -> Vec<u8> {
    let mut out = Vec::with_capacity(text.len());
    for ch in text.chars() {
        let byte = match ch {
            '\x20'..='\x7E' => ch as u8,
            '\n' => b'\n',
            'á' => 0xA0,
            'í' => 0xA1,
            'ó' => 0xA2,
            'ú' => 0xA3,
            'ñ' => 0xA4,
            'Ñ' => 0xA5,
            'Á' => 0xB5,
            'É' => 0x90,
            'Í' => 0xD6,
            'Ó' => 0xE0,
            'Ú' => 0xE9,
            'é' => 0x82,
            'ü' => 0x81,
            'Ü' => 0x9A,
            '¿' => 0xA8,
            '¡' => 0xAD,
            '°' | 'º' => 0xF8,
            '·' => b'-',
            '—' | '–' => b'-',
            _ => b'?',
        };
        out.push(byte);
    }
    out
}

fn push_text(buf: &mut Vec<u8>, text: &str) {
    buf.extend_from_slice(&encode_cp858(text));
}

fn push_line(buf: &mut Vec<u8>, text: &str) {
    push_text(buf, text);
    buf.push(b'\n');
}

fn format_two_col(left: &str, right: &str, width: usize) -> String {
    let l_len = left.chars().count();
    let r_len = right.chars().count();
    if l_len + r_len + 1 >= width {
        format!("{left} {right}")
    } else {
        let spaces = width - l_len - r_len;
        format!("{left}{}{right}", " ".repeat(spaces))
    }
}

fn format_date_gt(iso: &str) -> String {
    // Convierte "YYYY-MM-DD HH:MM:SS" -> "DD-MM-YYYY HH:MM:SS"
    if iso.len() >= 19 && iso.as_bytes()[4] == b'-' && iso.as_bytes()[7] == b'-' {
        format!(
            "{}-{}-{} {}",
            &iso[8..10],
            &iso[5..7],
            &iso[0..4],
            &iso[11..19]
        )
    } else {
        iso.to_string()
    }
}

/// Convierte una imagen PNG/JPG local a un comando ESC/POS raster monocromo (`GS v 0`).
/// En Windows usa System.Drawing (.NET integrado) sin dependencias externas.
#[cfg(target_os = "windows")]
fn encode_logo_raster_from_path(logo_path: &Path) -> Option<Vec<u8>> {
    use base64::Engine;
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;

    let path_str = logo_path.to_str()?;
    let lower = path_str.to_ascii_lowercase();
    if lower.ends_with(".svg") {
        return None;
    }

    let script = r#"
Add-Type -AssemblyName System.Drawing
$img = [System.Drawing.Image]::FromFile($env:PASES_LOGO_PATH)
$maxW = 340; $maxH = 140
$scale = [Math]::Min([Math]::Min($maxW / $img.Width, $maxH / $img.Height), 1.0)
$w = [Math]::Max(8, [int][Math]::Round($img.Width * $scale))
$h = [Math]::Max(8, [int][Math]::Round($img.Height * $scale))
$bmp = New-Object System.Drawing.Bitmap($w, $h)
$g = [System.Drawing.Graphics]::FromImage($bmp)
$g.Clear([System.Drawing.Color]::White)
$g.InterpolationMode = [System.Drawing.Drawing2D.InterpolationMode]::HighQualityBicubic
$g.DrawImage($img, 0, 0, $w, $h)
$g.Dispose(); $img.Dispose()
$wb = [int][Math]::Floor(($w + 7) / 8)
$bytes = New-Object byte[] (8 + $wb * $h)
$bytes[0]=0x1D; $bytes[1]=0x76; $bytes[2]=0x30; $bytes[3]=0x00
$bytes[4]=[byte]($wb -band 0xFF); $bytes[5]=[byte](($wb -shr 8) -band 0xFF)
$bytes[6]=[byte]($h -band 0xFF); $bytes[7]=[byte](($h -shr 8) -band 0xFF)
$idx = 8
for ($y=0; $y -lt $h; $y++) {
  for ($bx=0; $bx -lt $wb; $bx++) {
    $b = 0
    for ($bit=0; $bit -lt 8; $bit++) {
      $x = $bx * 8 + $bit
      if ($x -lt $w) {
        $px = $bmp.GetPixel($x, $y)
        $luma = 0.299 * $px.R + 0.587 * $px.G + 0.114 * $px.B
        if ($luma -lt 175) { $b = $b -bor (0x80 -shr $bit) }
      }
    }
    $bytes[$idx++] = [byte]$b
  }
}
$bmp.Dispose()
[Convert]::ToBase64String($bytes)
"#;

    let output = std::process::Command::new("powershell")
        .creation_flags(CREATE_NO_WINDOW)
        .env("PASES_LOGO_PATH", path_str)
        .args(["-NoProfile", "-Command", script])
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    let b64 = String::from_utf8_lossy(&output.stdout).trim().to_string();
    base64::engine::general_purpose::STANDARD.decode(b64).ok()
}

#[cfg(not(target_os = "windows"))]
fn encode_logo_raster_from_path(_logo_path: &Path) -> Option<Vec<u8>> {
    None
}

fn copy_label(total_copies: u32, index: u32) -> String {
    if total_copies <= 1 {
        "COPIA CLIENTE".into()
    } else if index == 0 {
        "COPIA HOTEL".into()
    } else if index + 1 == total_copies {
        "COPIA CLIENTE".into()
    } else {
        format!("COPIA {}", index + 1)
    }
}

/// Construye el payload ESC/POS completo (todas las copias + corte + cajon opcional).
pub fn build_ticket_escpos(
    ticket: &PrintTicket,
    printer: &Printer,
    logo_path: Option<&Path>,
) -> Vec<u8> {
    let mut buf = Vec::with_capacity(2048);
    let copies = ticket.copies.clamp(1, 5);
    let raster = if printer.print_logo {
        logo_path.and_then(encode_logo_raster_from_path)
    } else {
        None
    };

    // Pulso de cajon de dinero (solo si la impresora lo tiene activo y es pago EFECTIVO).
    if printer.open_cash_drawer && ticket.pass.payment_name.to_uppercase().contains("EFECTIVO") {
        // ESC p 0 25 250
        buf.extend_from_slice(&[0x1B, 0x70, 0x00, 0x19, 0xFA]);
    }

    for copy_idx in 0..copies {
        // ESC @ (Reset) + ESC t 19 (CP858)
        buf.extend_from_slice(&[0x1B, 0x40, 0x1B, 0x74, 0x13]);

        // Centrado: logo y encabezado
        buf.extend_from_slice(&[0x1B, 0x61, 0x01]);
        if let Some(ref logo) = raster {
            buf.extend_from_slice(logo);
            buf.push(b'\n');
        }

        // Nombre del hotel en doble altura/ancho + negrita
        buf.extend_from_slice(&[0x1B, 0x45, 0x01, 0x1D, 0x21, 0x11]);
        push_line(&mut buf, &ticket.hotel.name);
        // Subtitulo en normal negrita
        buf.extend_from_slice(&[0x1D, 0x21, 0x00]);
        push_line(&mut buf, &ticket.hotel.subtitle.to_uppercase());
        buf.push(b'\n');

        // Separador y linea de folio + acumulados A# N# (doble altura + negrita)
        buf.extend_from_slice(&[0x1B, 0x61, 0x00]);
        push_line(&mut buf, &"=".repeat(LINE_WIDTH));
        buf.extend_from_slice(&[0x1D, 0x21, 0x01, 0x1B, 0x45, 0x01]);
        let folio_left = format!("N° {}", ticket.pass.folio);
        let daily_right = format!("A{} N{}", ticket.daily.adults, ticket.daily.children);
        push_line(&mut buf, &format_two_col(&folio_left, &daily_right, LINE_WIDTH));
        buf.extend_from_slice(&[0x1D, 0x21, 0x00]);
        push_line(&mut buf, &"=".repeat(LINE_WIDTH));

        if ticket.pass.status == "ANULADO" {
            buf.extend_from_slice(&[0x1B, 0x61, 0x01, 0x1D, 0x21, 0x01]);
            push_line(&mut buf, "*** PASE ANULADO ***");
            buf.extend_from_slice(&[0x1D, 0x21, 0x00]);
        }

        // Franja destacada del tipo de servicio (centrada, doble altura, negrita)
        buf.extend_from_slice(&[0x1B, 0x61, 0x01, 0x1D, 0x21, 0x01, 0x1B, 0x45, 0x01]);
        push_line(&mut buf, &ticket.pass.service_name);
        buf.extend_from_slice(&[0x1D, 0x21, 0x00]);
        push_line(&mut buf, &"-".repeat(LINE_WIDTH));

        // Marca de reimpresion visible
        if ticket.is_reprint {
            buf.extend_from_slice(&[0x1B, 0x61, 0x01, 0x1D, 0x21, 0x01, 0x1B, 0x45, 0x01]);
            push_line(&mut buf, "** REIMPRESIÓN **");
            buf.extend_from_slice(&[0x1D, 0x21, 0x00]);
            push_line(
                &mut buf,
                &format!(
                    "No. {} - {}",
                    ticket.reprint_no.unwrap_or(1),
                    format_date_gt(&ticket.printed_at)
                ),
            );
            push_line(&mut buf, &"-".repeat(LINE_WIDTH));
        }

        // Campos principales (alineacion izquierda, negrita para legibilidad termica)
        buf.extend_from_slice(&[0x1B, 0x61, 0x00, 0x1B, 0x45, 0x01]);
        push_line(
            &mut buf,
            &format_two_col("FECHA:", &format_date_gt(&ticket.pass.created_at), LINE_WIDTH),
        );
        push_line(
            &mut buf,
            &format_two_col("FORMA PAGO:", &ticket.pass.payment_name, LINE_WIDTH),
        );
        push_line(&mut buf, &"-".repeat(LINE_WIDTH));
        push_line(
            &mut buf,
            &format_two_col("AREA:", &ticket.pass.area_name, LINE_WIDTH),
        );
        push_line(
            &mut buf,
            &format_two_col("ADULTOS:", &ticket.pass.adults.to_string(), LINE_WIDTH),
        );
        push_line(
            &mut buf,
            &format_two_col("NIÑOS:", &ticket.pass.children.to_string(), LINE_WIDTH),
        );

        // TOTAL destacado en doble altura + negrita
        push_line(&mut buf, &"=".repeat(LINE_WIDTH));
        buf.extend_from_slice(&[0x1D, 0x21, 0x01, 0x1B, 0x45, 0x01]);
        let total_str = format!("Q {:>9.2}", ticket.pass.total);
        push_line(&mut buf, &format_two_col("TOTAL:", &total_str, LINE_WIDTH));
        buf.extend_from_slice(&[0x1D, 0x21, 0x00]);
        push_line(&mut buf, &"=".repeat(LINE_WIDTH));

        // Nombre del cliente y Factura
        push_line(&mut buf, "NOMBRE:");
        buf.extend_from_slice(&[0x1D, 0x21, 0x01]);
        push_line(&mut buf, &ticket.pass.customer_name);
        buf.extend_from_slice(&[0x1D, 0x21, 0x00]);
        push_line(
            &mut buf,
            &format_two_col(
                "FACTURA:",
                if ticket.pass.requires_invoice { "SÍ" } else { "NO" },
                LINE_WIDTH,
            ),
        );
        buf.push(b'\n');

        // Pie de copia
        buf.extend_from_slice(&[0x1B, 0x61, 0x01]);
        push_line(&mut buf, &"-".repeat(LINE_WIDTH));
        push_line(&mut buf, &copy_label(copies, copy_idx));
        push_line(&mut buf, "*Este documento no es una Factura*");
        buf.extend_from_slice(&[0x1B, 0x45, 0x00]);
        push_line(
            &mut buf,
            &format!("Impreso: {}", format_date_gt(&ticket.printed_at)),
        );

        // Avance de papel y corte
        buf.extend_from_slice(b"\n\n\n\n");
        match printer.cut_mode.as_str() {
            "FULL" => buf.extend_from_slice(&[0x1D, 0x56, 0x00]),
            "NONE" => {}
            _ => buf.extend_from_slice(&[0x1D, 0x56, 0x42, 0x00]), // Partial cut
        }
    }

    buf
}
