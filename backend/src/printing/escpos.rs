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

/// Renderiza todas las copias del ticket con el mismo diseño grafico de la vista web
/// (576 px = 72 mm reales a 203 DPI) y devuelve el payload ESC/POS `GS v 0` (en tiras de 256 px)
/// por cada copia. Usa System.Drawing (.NET integrado en Windows) sin dependencias externas.
#[cfg(target_os = "windows")]
fn render_graphical_ticket_copies(
    ticket: &PrintTicket,
    printer: &Printer,
    logo_path: Option<&Path>,
    copies: u32,
) -> Option<Vec<Vec<u8>>> {
    use base64::Engine;
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;

    let copy_labels: Vec<String> = (0..copies).map(|i| copy_label(copies, i)).collect();
    let logo_str = if printer.print_logo {
        logo_path
            .and_then(|p| p.to_str())
            .filter(|p| !p.to_ascii_lowercase().ends_with(".svg"))
            .unwrap_or("")
    } else {
        ""
    };

    let payload_json = serde_json::json!({
        "hotel_name": ticket.hotel.name,
        "hotel_subtitle": ticket.hotel.subtitle.to_uppercase(),
        "folio": format!("N\u{00B0} {}", ticket.pass.folio),
        "daily": format!("A{} N{}", ticket.daily.adults, ticket.daily.children),
        "is_cancelled": ticket.pass.status == "ANULADO",
        "cancelled_text": "*** PASE ANULADO ***",
        "service_name": ticket.pass.service_name,
        "is_reprint": ticket.is_reprint,
        "reprint_title": "** REIMPRESI\u{00D3}N **",
        "reprint_sub": format!(
            "No. {} \u{00B7} {}",
            ticket.reprint_no.unwrap_or(1),
            format_date_gt(&ticket.printed_at)
        ),
        "fecha_label": "FECHA:",
        "fecha": format_date_gt(&ticket.pass.created_at),
        "pago_label": "FORMA PAGO:",
        "pago": ticket.pass.payment_name,
        "area_label": "AREA:",
        "area": ticket.pass.area_name,
        "adults_label": "ADULTOS:",
        "adults": ticket.pass.adults.to_string(),
        "children_label": "NI\u{00D1}OS:",
        "children": ticket.pass.children.to_string(),
        "total_label": "TOTAL:",
        "total": format!("Q {:.2}", ticket.pass.total),
        "name_label": "NOMBRE:",
        "customer_name": ticket.pass.customer_name,
        "invoice_label": "FACTURA:",
        "invoice": if ticket.pass.requires_invoice { "S\u{00CD}" } else { "NO" },
        "legend": "*Este documento no es una Factura*",
        "printed_line": format!("Impreso: {}", format_date_gt(&ticket.printed_at)),
        "copy_labels": copy_labels,
        "font_scale": (ticket.hotel.ticket_font_scale.clamp(80, 135) as f64) / 100.0,
        "print_logo": printer.print_logo,
        "logo_path": logo_str,
    });

    let b64_payload = base64::engine::general_purpose::STANDARD.encode(payload_json.to_string());

    let script = r#"
Add-Type -AssemblyName System.Drawing
$json = [System.Text.Encoding]::UTF8.GetString([Convert]::FromBase64String($env:PASES_TICKET_B64))
$t = $json | ConvertFrom-Json

$W = 576
$padX = 16
$innerW = $W - ($padX * 2)
$scale = [double]$t.font_scale
if ($scale -lt 0.8 -or $scale -gt 1.35) { $scale = 1.0 }

$fLogo    = [System.Drawing.Font]::new("Georgia",  [float](20 * $scale), [System.Drawing.FontStyle]::Bold,    [System.Drawing.GraphicsUnit]::Pixel)
$fTag     = [System.Drawing.Font]::new("Segoe UI", [float](19 * $scale), [System.Drawing.FontStyle]::Bold,    [System.Drawing.GraphicsUnit]::Pixel)
$fFolio   = [System.Drawing.Font]::new("Consolas", [float](26 * $scale), [System.Drawing.FontStyle]::Bold,    [System.Drawing.GraphicsUnit]::Pixel)
$fService = [System.Drawing.Font]::new("Segoe UI", [float](25 * $scale), [System.Drawing.FontStyle]::Bold,    [System.Drawing.GraphicsUnit]::Pixel)
$fRow     = [System.Drawing.Font]::new("Segoe UI", [float](22 * $scale), [System.Drawing.FontStyle]::Bold,    [System.Drawing.GraphicsUnit]::Pixel)
$fTotal   = [System.Drawing.Font]::new("Consolas", [float](27 * $scale), [System.Drawing.FontStyle]::Bold,    [System.Drawing.GraphicsUnit]::Pixel)
$fName    = [System.Drawing.Font]::new("Segoe UI", [float](23 * $scale), [System.Drawing.FontStyle]::Bold,    [System.Drawing.GraphicsUnit]::Pixel)
$fFoot    = [System.Drawing.Font]::new("Segoe UI", [float](20 * $scale), [System.Drawing.FontStyle]::Bold,    [System.Drawing.GraphicsUnit]::Pixel)
$fPrinted = [System.Drawing.Font]::new("Segoe UI", [float](18 * $scale), [System.Drawing.FontStyle]::Regular, [System.Drawing.GraphicsUnit]::Pixel)

$blackBrush = [System.Drawing.Brushes]::Black
$penSolid   = [System.Drawing.Pen]::new([System.Drawing.Color]::Black, 3)
$penThin    = [System.Drawing.Pen]::new([System.Drawing.Color]::Black, 2)
$penDash    = [System.Drawing.Pen]::new([System.Drawing.Color]::Black, 2)
$penDash.DashPattern = [float[]]@(4, 3)

$sfCenter = [System.Drawing.StringFormat]::GenericTypographic.Clone()
$sfCenter.Alignment = [System.Drawing.StringAlignment]::Center
$sfCenter.LineAlignment = [System.Drawing.StringAlignment]::Near

$sfCenterMid = [System.Drawing.StringFormat]::GenericTypographic.Clone()
$sfCenterMid.Alignment = [System.Drawing.StringAlignment]::Center
$sfCenterMid.LineAlignment = [System.Drawing.StringAlignment]::Center

$sfLeft = [System.Drawing.StringFormat]::GenericTypographic.Clone()
$sfLeft.Alignment = [System.Drawing.StringAlignment]::Near
$sfLeft.LineAlignment = [System.Drawing.StringAlignment]::Near

$sfRight = [System.Drawing.StringFormat]::GenericTypographic.Clone()
$sfRight.Alignment = [System.Drawing.StringAlignment]::Far
$sfRight.LineAlignment = [System.Drawing.StringAlignment]::Near

$script_packer = @'
using System;
using System.Drawing;
using System.Drawing.Imaging;
using System.IO;
using System.Runtime.InteropServices;

public static class EscPosPacker {
    public static Bitmap TrimLogo(Image src) {
        int w = src.Width;
        int h = src.Height;
        Bitmap flat = new Bitmap(w, h, PixelFormat.Format24bppRgb);
        using (Graphics g = Graphics.FromImage(flat)) {
            g.Clear(Color.White);
            g.DrawImage(src, 0, 0, w, h);
        }
        Rectangle full = new Rectangle(0, 0, w, h);
        BitmapData data = flat.LockBits(full, ImageLockMode.ReadOnly, PixelFormat.Format24bppRgb);
        int stride = data.Stride;
        byte[] raw = new byte[stride * h];
        Marshal.Copy(data.Scan0, raw, 0, raw.Length);
        flat.UnlockBits(data);

        int minX = w, maxX = -1, minY = h, maxY = -1;
        for (int y = 0; y < h; y++) {
            int rowOff = y * stride;
            for (int x = 0; x < w; x++) {
                int p = rowOff + x * 3;
                int luma = 299 * raw[p + 2] + 587 * raw[p + 1] + 114 * raw[p];
                if (luma < 230000) {
                    if (x < minX) minX = x;
                    if (x > maxX) maxX = x;
                    if (y < minY) minY = y;
                    if (y > maxY) maxY = y;
                }
            }
        }
        if (maxX < minX || maxY < minY) {
            return flat;
        }
        Rectangle crop = new Rectangle(minX, minY, maxX - minX + 1, maxY - minY + 1);
        Bitmap trimmed = flat.Clone(crop, PixelFormat.Format24bppRgb);
        flat.Dispose();
        return trimmed;
    }

    public static string Pack(Bitmap bmp, int height) {
        int width = bmp.Width;
        int wb = width / 8;
        Rectangle rect = new Rectangle(0, 0, width, height);
        BitmapData data = bmp.LockBits(rect, ImageLockMode.ReadOnly, PixelFormat.Format24bppRgb);
        int stride = data.Stride;
        byte[] raw = new byte[stride * height];
        Marshal.Copy(data.Scan0, raw, 0, raw.Length);
        bmp.UnlockBits(data);

        using (MemoryStream ms = new MemoryStream()) {
            const int stripMax = 256;
            for (int y0 = 0; y0 < height; y0 += stripMax) {
                int sh = Math.Min(stripMax, height - y0);
                ms.WriteByte(0x1D);
                ms.WriteByte(0x76);
                ms.WriteByte(0x30);
                ms.WriteByte(0x00);
                ms.WriteByte((byte)(wb & 0xFF));
                ms.WriteByte((byte)((wb >> 8) & 0xFF));
                ms.WriteByte((byte)(sh & 0xFF));
                ms.WriteByte((byte)((sh >> 8) & 0xFF));

                byte[] buf = new byte[wb * sh];
                int idx = 0;
                for (int dy = 0; dy < sh; dy++) {
                    int rowOff = (y0 + dy) * stride;
                    for (int bx = 0; bx < wb; bx++) {
                        int b = 0;
                        int pOff = rowOff + bx * 24;
                        for (int bit = 0; bit < 8; bit++) {
                            int luma = 299 * raw[pOff + 2] + 587 * raw[pOff + 1] + 114 * raw[pOff];
                            if (luma < 175000) {
                                b |= (0x80 >> bit);
                            }
                            pOff += 3;
                        }
                        buf[idx++] = (byte)b;
                    }
                }
                ms.Write(buf, 0, buf.Length);
            }
            return Convert.ToBase64String(ms.ToArray());
        }
    }
}
'@
Add-Type -TypeDefinition $script_packer -ReferencedAssemblies System.Drawing

$logoImg = $null
if ($t.print_logo -and $t.logo_path -and (Test-Path $t.logo_path)) {
    try {
        $srcImg = [System.Drawing.Image]::FromFile($t.logo_path)
        $logoImg = [EscPosPacker]::TrimLogo($srcImg)
        $srcImg.Dispose()
    } catch {
        $logoImg = $null
    }
}

function Convert-BitmapToEscPos([System.Drawing.Bitmap]$bmp, [int]$height) {
    return [EscPosPacker]::Pack($bmp, $height)
}

foreach ($copyLbl in $t.copy_labels) {
    $bmp = [System.Drawing.Bitmap]::new($W, 1800, [System.Drawing.Imaging.PixelFormat]::Format24bppRgb)
    $g = [System.Drawing.Graphics]::FromImage($bmp)
    $g.Clear([System.Drawing.Color]::White)
    $g.TextRenderingHint = [System.Drawing.Text.TextRenderingHint]::SingleBitPerPixelGridFit
    $g.SmoothingMode = [System.Drawing.Drawing2D.SmoothingMode]::None

    $y = 0

    if ($t.print_logo) {
        if ($logoImg -ne $null) {
            $maxLW = 360; $maxLH = 92
            $sc = [Math]::Min([Math]::Min($maxLW / $logoImg.Width, $maxLH / $logoImg.Height), 1.0)
            $lw = [Math]::Max(8, [int][Math]::Round($logoImg.Width * $sc))
            $lh = [Math]::Max(8, [int][Math]::Round($logoImg.Height * $sc))
            $lx = [int](($W - $lw) / 2)
            $g.InterpolationMode = [System.Drawing.Drawing2D.InterpolationMode]::HighQualityBicubic
            $g.DrawImage($logoImg, $lx, $y, $lw, $lh)
            $y += $lh + 5
        } else {
            $logoSize = [int][Math]::Round(54 * $scale)
            $logoX = [int](($W - $logoSize) / 2)
            $g.DrawRectangle($penSolid, $logoX, $y + 1, $logoSize, $logoSize)
            $g.DrawRectangle($penThin, $logoX + 5, $y + 6, $logoSize - 10, $logoSize - 10)
            $g.DrawString("JL", $fLogo, $blackBrush, [System.Drawing.RectangleF]::new($logoX, $y + 1, $logoSize, $logoSize), $sfCenterMid)
            $y += $logoSize + 5
        }
    }

    if ($t.hotel_subtitle) {
        $sz = $g.MeasureString($t.hotel_subtitle, $fTag, $innerW, $sfCenter)
        $g.DrawString($t.hotel_subtitle, $fTag, $blackBrush, [System.Drawing.RectangleF]::new($padX, $y, $innerW, $sz.Height + 4), $sfCenter)
        $y += [int][Math]::Ceiling($sz.Height) + 5
    } else {
        $y += 3
    }

    # Folio + Acumulados A# N#
    $g.DrawLine($penSolid, $padX, $y, $W - $padX, $y)
    $y += 5
    $folioH = [int][Math]::Ceiling($g.MeasureString($t.folio, $fFolio, $innerW, $sfLeft).Height)
    $g.DrawString($t.folio, $fFolio, $blackBrush, [System.Drawing.RectangleF]::new($padX, $y, $innerW, $folioH + 4), $sfLeft)
    $g.DrawString($t.daily, $fFolio, $blackBrush, [System.Drawing.RectangleF]::new($padX, $y, $innerW, $folioH + 4), $sfRight)
    $y += $folioH + 4
    $g.DrawLine($penSolid, $padX, $y, $W - $padX, $y)
    $y += 7

    # Anulado
    if ($t.is_cancelled) {
        $szC = $g.MeasureString($t.cancelled_text, $fService, $innerW - 16, $sfCenter)
        $cH = [int][Math]::Ceiling($szC.Height) + 10
        $g.DrawRectangle($penSolid, $padX, $y, $innerW, $cH)
        $g.DrawString($t.cancelled_text, $fService, $blackBrush, [System.Drawing.RectangleF]::new($padX + 8, $y + 5, $innerW - 16, $szC.Height + 4), $sfCenter)
        $y += $cH + 6
    }

    # Servicio (recuadro)
    $svcW = $innerW - 16
    $szSvc = $g.MeasureString($t.service_name, $fService, $svcW, $sfCenter)
    $boxH = [int][Math]::Ceiling($szSvc.Height) + 10
    $g.DrawRectangle($penSolid, $padX, $y, $innerW, $boxH)
    $g.DrawString($t.service_name, $fService, $blackBrush, [System.Drawing.RectangleF]::new($padX + 8, $y + 5, $svcW, $szSvc.Height + 4), $sfCenter)
    $y += $boxH + 7

    # Reimpresion
    if ($t.is_reprint) {
        $szR1 = $g.MeasureString($t.reprint_title, $fRow, $innerW - 16, $sfCenter)
        $szR2 = $g.MeasureString($t.reprint_sub, $fPrinted, $innerW - 16, $sfCenter)
        $rH = [int][Math]::Ceiling($szR1.Height + $szR2.Height) + 10
        $g.DrawRectangle($penDash, $padX, $y, $innerW, $rH)
        $g.DrawString($t.reprint_title, $fRow, $blackBrush, [System.Drawing.RectangleF]::new($padX + 8, $y + 4, $innerW - 16, $szR1.Height + 4), $sfCenter)
        $g.DrawString($t.reprint_sub, $fPrinted, $blackBrush, [System.Drawing.RectangleF]::new($padX + 8, $y + 5 + [int][Math]::Ceiling($szR1.Height), $innerW - 16, $szR2.Height + 4), $sfCenter)
        $y += $rH + 6
    }

    function Draw-TicketRow([string]$lbl, [string]$val) {
        $szL = $g.MeasureString($lbl, $fRow, $innerW, $sfLeft)
        $wL = $szL.Width + 10
        $valW = [Math]::Max(120, $innerW - $wL)
        $szR = $g.MeasureString($val, $fRow, [int]$valW, $sfRight)
        $h = [int][Math]::Ceiling([Math]::Max($szL.Height, $szR.Height))
        $g.DrawString($lbl, $fRow, $blackBrush, [System.Drawing.RectangleF]::new($padX, $script:y, $innerW, $h + 4), $sfLeft)
        $g.DrawString($val, $fRow, $blackBrush, [System.Drawing.RectangleF]::new($padX + $wL, $script:y, $valW, $h + 4), $sfRight)
        $script:y += $h + 3
    }

    Draw-TicketRow $t.fecha_label $t.fecha
    Draw-TicketRow $t.pago_label $t.pago

    $y += 2
    $g.DrawLine($penDash, $padX, $y, $W - $padX, $y)
    $y += 5

    Draw-TicketRow $t.area_label $t.area
    Draw-TicketRow $t.adults_label $t.adults
    Draw-TicketRow $t.children_label $t.children

    # TOTAL
    $y += 3
    $g.DrawLine($penSolid, $padX, $y, $W - $padX, $y)
    $y += 5
    $totH = [int][Math]::Ceiling($g.MeasureString($t.total_label, $fTotal, $innerW, $sfLeft).Height)
    $g.DrawString($t.total_label, $fTotal, $blackBrush, [System.Drawing.RectangleF]::new($padX, $y, $innerW, $totH + 4), $sfLeft)
    $g.DrawString($t.total, $fTotal, $blackBrush, [System.Drawing.RectangleF]::new($padX, $y, $innerW, $totH + 4), $sfRight)
    $y += $totH + 4
    $g.DrawLine($penSolid, $padX, $y, $W - $padX, $y)
    $y += 5

    # NOMBRE + FACTURA
    $hLbl = [int][Math]::Ceiling($g.MeasureString($t.name_label, $fRow, $innerW, $sfLeft).Height)
    $g.DrawString($t.name_label, $fRow, $blackBrush, [System.Drawing.RectangleF]::new($padX, $y, $innerW, $hLbl + 4), $sfLeft)
    $y += $hLbl + 2
    $szName = $g.MeasureString($t.customer_name, $fName, $innerW, $sfLeft)
    $g.DrawString($t.customer_name, $fName, $blackBrush, [System.Drawing.RectangleF]::new($padX, $y, $innerW, $szName.Height + 4), $sfLeft)
    $y += [int][Math]::Ceiling($szName.Height) + 3

    Draw-TicketRow $t.invoice_label $t.invoice

    # Pie
    $y += 3
    $g.DrawLine($penSolid, $padX, $y, $W - $padX, $y)
    $y += 5

    $szCopy = $g.MeasureString($copyLbl, $fFoot, $innerW, $sfCenter)
    $g.DrawString($copyLbl, $fFoot, $blackBrush, [System.Drawing.RectangleF]::new($padX, $y, $innerW, $szCopy.Height + 4), $sfCenter)
    $y += [int][Math]::Ceiling($szCopy.Height) + 2

    $szLeg = $g.MeasureString($t.legend, $fFoot, $innerW, $sfCenter)
    $g.DrawString($t.legend, $fFoot, $blackBrush, [System.Drawing.RectangleF]::new($padX, $y, $innerW, $szLeg.Height + 4), $sfCenter)
    $y += [int][Math]::Ceiling($szLeg.Height) + 2

    $szPr = $g.MeasureString($t.printed_line, $fPrinted, $innerW, $sfCenter)
    $g.DrawString($t.printed_line, $fPrinted, $blackBrush, [System.Drawing.RectangleF]::new($padX, $y, $innerW, $szPr.Height + 4), $sfCenter)
    $y += [int][Math]::Ceiling($szPr.Height) + 4

    $finalH = [Math]::Min(1790, [Math]::Max(64, $y))
    $g.Dispose()
    Write-Output (Convert-BitmapToEscPos $bmp $finalH)
    $bmp.Dispose()
}

if ($logoImg -ne $null) { $logoImg.Dispose() }
"#;

    let output = std::process::Command::new("powershell")
        .creation_flags(CREATE_NO_WINDOW)
        .env("PASES_TICKET_B64", &b64_payload)
        .args(["-NoProfile", "-Command", script])
        .output()
        .ok()?;
    if !output.status.success() {
        tracing::warn!(
            "No se pudo renderizar el ticket grafico ESC/POS, usando respaldo de texto: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        );
        return None;
    }

    let mut out = Vec::with_capacity(copies as usize);
    for line in String::from_utf8_lossy(&output.stdout).lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let decoded = base64::engine::general_purpose::STANDARD
            .decode(trimmed)
            .ok()?;
        out.push(decoded);
    }

    if out.len() == copies as usize {
        Some(out)
    } else {
        None
    }
}

#[cfg(not(target_os = "windows"))]
fn render_graphical_ticket_copies(
    _ticket: &PrintTicket,
    _printer: &Printer,
    _logo_path: Option<&Path>,
    _copies: u32,
) -> Option<Vec<Vec<u8>>> {
    None
}

/// Convierte una imagen PNG/JPG local a un comando ESC/POS raster monocromo (`GS v 0`).
/// Usado como respaldo cuando no se usa el renderizado grafico completo.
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
    let mut buf = Vec::with_capacity(4096);
    let copies = ticket.copies.clamp(1, 5);

    // Pulso de cajon de dinero (solo si la impresora lo tiene activo y es pago EFECTIVO).
    if printer.open_cash_drawer && ticket.pass.payment_name.to_uppercase().contains("EFECTIVO") {
        // ESC p 0 25 250
        buf.extend_from_slice(&[0x1B, 0x70, 0x00, 0x19, 0xFA]);
    }

    // Camino principal en Windows: renderiza el mismo ticket grafico compacto de la vista web
    // (576 px = 72 mm reales a 203 DPI) para que imprimir directo por IP y reimprimir sean identicos.
    if let Some(raster_copies) = render_graphical_ticket_copies(ticket, printer, logo_path, copies) {
        for raster in raster_copies {
            // ESC @ (Reset) + centrado
            buf.extend_from_slice(&[0x1B, 0x40, 0x1B, 0x61, 0x01]);
            buf.extend_from_slice(&raster);
            match printer.cut_mode.as_str() {
                "FULL" => {
                    buf.extend_from_slice(b"\n\n");
                    buf.extend_from_slice(&[0x1D, 0x56, 0x00]);
                }
                "NONE" => {
                    buf.extend_from_slice(b"\n\n");
                }
                _ => {
                    // GS V 66 n: alimenta justo la distancia a la cuchilla + ~2 mm (sin espacio extra abajo)
                    buf.extend_from_slice(&[0x1D, 0x56, 0x42, 0x10]);
                }
            }
        }
        return buf;
    }

    // Respaldo de texto ESC/POS (Linux / fallback)
    let raster = if printer.print_logo {
        logo_path.and_then(encode_logo_raster_from_path)
    } else {
        None
    };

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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::pass::{HotelInfo, Pass, PassTotals};

    #[test]
    fn builds_graphical_escpos_for_two_copies() {
        let ticket = PrintTicket {
            pass: Pass {
                id: 1,
                folio: 14799,
                service_type_id: 1,
                service_name: "PASE CONSUMIBLE".into(),
                area_id: 1,
                area_name: "FLOR DE CAFÉ".into(),
                payment_method_id: 1,
                payment_name: "EFECTIVO".into(),
                adults: 2,
                children: 1,
                price_adult: 50.0,
                price_child: 0.0,
                total: 100.0,
                customer_name: "EGUENIA HERNANDEZ".into(),
                requires_invoice: false,
                status: "EMITIDO".into(),
                seller_id: Some(1),
                seller_name: "ADMIN".into(),
                area_consumo: None,
                monto_cuenta: None,
                no_chk: None,
                liquidated_at: None,
                liquidated_by: None,
                cancelled_at: None,
                cancelled_by: None,
                cancel_reason: None,
                verified: false,
                verified_at: None,
                verified_by: None,
                print_count: 1,
                reprint_count: 0,
                created_at: "2026-12-01 15:57:20".into(),
                business_date: "2026-12-01".into(),
            },
            daily: PassTotals {
                passes: 1,
                adults: 3,
                children: 1,
                charged_total: 100.0,
                consumption_total: 0.0,
            },
            is_reprint: false,
            reprint_no: None,
            copies: 2,
            printed_at: "2026-12-01 15:57:23".into(),
            printed_by: "ADMIN".into(),
            hotel: HotelInfo {
                name: "JARDINES DEL LAGO".into(),
                subtitle: "PASE CONSUMIBLE".into(),
                has_logo: false,
                logo_url: None,
                ticket_font_scale: 100,
            },
        };
        let printer = Printer {
            id: 2,
            name: "POS-80C".into(),
            connection_type: "NETWORK".into(),
            delivery_mode: "DIRECT".into(),
            host: "192.168.10.56".into(),
            port: 9100,
            local_printer_name: String::new(),
            bridge_agent_id: None,
            print_logo: true,
            cut_mode: "PARTIAL".into(),
            open_cash_drawer: false,
            active: true,
            is_default: true,
            created_at: "2026-12-01 15:57:23".into(),
        };

        let bytes = build_ticket_escpos(&ticket, &printer, None);
        assert!(bytes.len() > 20_000, "expected raster payload, got {} bytes", bytes.len());
        // Should contain GS v 0 header for 576px width (wb = 72 = 0x48)
        let header = [0x1D, 0x76, 0x30, 0x00, 72, 0];
        assert!(
            bytes.windows(header.len()).any(|w| w == header),
            "missing GS v 0 raster header"
        );
    }
}
