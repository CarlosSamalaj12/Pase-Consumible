import type { Pass, PassTotals } from '../types';
import { formatDate, formatTime, statusLabel } from '../utils/format';

interface ExportOptions {
  rows: Pass[];
  totals: PassTotals;
  dateFrom: string;
  dateTo: string;
  generatedBy: string;
}

const MONEY_FORMAT = '"Q" #,##0.00';
const BORDER_COLOR = 'FFDDD6C7';

export async function exportPassesToExcel({
  rows,
  totals,
  dateFrom,
  dateTo,
  generatedBy,
}: ExportOptions): Promise<void> {
  const ExcelJS = (await import('exceljs')).default;
  const workbook = new ExcelJS.Workbook();
  workbook.creator = 'Pases · Jardines del Lago';
  workbook.created = new Date();

  const sheet = workbook.addWorksheet('Pases', {
    views: [{ state: 'frozen', ySplit: 4 }],
    pageSetup: { orientation: 'landscape', fitToPage: true, fitToWidth: 1 },
  });

  const headers = [
    'FOLIO',
    'FECHA',
    'HORA',
    'CLIENTE',
    'SERVICIO',
    'ÁREA',
    'FORMA PAGO',
    'ADULTOS',
    'NIÑOS',
    'TOTAL',
    'FACTURA',
    'ESTADO',
    'ÁREA CONSUMO',
    'CUENTA',
    'No. CHK',
    'QUIEN EMITIÓ',
    'LIQUIDADO POR',
    'VERIFICADO',
    'VERIFICADO POR',
  ];
  const widths = [9, 12, 9, 28, 30, 16, 14, 9, 8, 12, 9, 15, 16, 12, 12, 22, 22, 12, 22];
  widths.forEach((width, index) => {
    sheet.getColumn(index + 1).width = width;
  });

  sheet.mergeCells(1, 1, 1, headers.length);
  const title = sheet.getCell(1, 1);
  title.value = 'JARDINES DEL LAGO · REPORTE DE PASES CONSUMIBLES';
  title.font = { name: 'Georgia', size: 16, bold: true, color: { argb: 'FF1F2421' } };
  title.alignment = { vertical: 'middle' };
  sheet.getRow(1).height = 28;

  sheet.mergeCells(2, 1, 2, headers.length);
  const subtitle = sheet.getCell(2, 1);
  subtitle.value =
    `Del ${formatDate(dateFrom)} al ${formatDate(dateTo)}  ·  Generado por ${generatedBy}  ·  ` +
    new Date().toLocaleString('es-GT');
  subtitle.font = { name: 'Calibri', size: 10, italic: true, color: { argb: 'FF5C564E' } };

  sheet.getRow(3).height = 6;

  const headerRow = sheet.addRow(headers);
  headerRow.height = 22;
  headerRow.eachCell((cell) => {
    cell.font = { name: 'Calibri', size: 10, bold: true, color: { argb: 'FFFCFBF8' } };
    cell.fill = { type: 'pattern', pattern: 'solid', fgColor: { argb: 'FF2F4F3E' } };
    cell.alignment = { vertical: 'middle', horizontal: 'center', wrapText: true };
    cell.border = {
      top: { style: 'thin', color: { argb: BORDER_COLOR } },
      left: { style: 'thin', color: { argb: BORDER_COLOR } },
      bottom: { style: 'thin', color: { argb: BORDER_COLOR } },
      right: { style: 'thin', color: { argb: BORDER_COLOR } },
    };
  });

  rows.forEach((pass) => {
    const row = sheet.addRow([
      pass.folio,
      formatDate(pass.created_at),
      formatTime(pass.created_at),
      pass.customer_name,
      pass.service_name,
      pass.area_name,
      pass.payment_name,
      pass.adults,
      pass.children,
      pass.total,
      pass.requires_invoice ? 'SÍ' : 'NO',
      statusLabel(pass.status).toUpperCase(),
      pass.area_consumo ?? '',
      pass.monto_cuenta ?? '',
      pass.no_chk ?? '',
      pass.seller_name,
      pass.liquidated_by ?? '',
      pass.verified ? 'SÍ' : 'NO',
      pass.verified_by ?? '',
    ]);
    row.height = 18;
    row.eachCell((cell, column) => {
      cell.font = { name: 'Calibri', size: 10, color: { argb: 'FF2B2623' } };
      cell.border = {
        top: { style: 'hair', color: { argb: BORDER_COLOR } },
        left: { style: 'hair', color: { argb: BORDER_COLOR } },
        bottom: { style: 'hair', color: { argb: BORDER_COLOR } },
        right: { style: 'hair', color: { argb: BORDER_COLOR } },
      };
      if (column === 10 || column === 14) {
        cell.numFmt = MONEY_FORMAT;
        cell.alignment = { horizontal: 'right' };
      }
      if ([1, 2, 3, 8, 9, 11, 12, 18].includes(column)) {
        cell.alignment = { horizontal: 'center' };
      }
    });
  });

  const totalsRow = sheet.addRow([
    '',
    '',
    '',
    'TOTALES',
    '',
    '',
    '',
    totals.adults,
    totals.children,
    totals.charged_total,
    '',
    `${totals.passes} pases`,
    '',
    totals.consumption_total,
    '',
    '',
    '',
    '',
    '',
  ]);
  totalsRow.height = 22;
  totalsRow.eachCell((cell, column) => {
    cell.font = { name: 'Calibri', size: 10, bold: true, color: { argb: 'FF1F2421' } };
    cell.fill = { type: 'pattern', pattern: 'solid', fgColor: { argb: 'FFEFECE4' } };
    cell.border = {
      top: { style: 'double', color: { argb: 'FF9A7B3E' } },
      left: { style: 'thin', color: { argb: BORDER_COLOR } },
      bottom: { style: 'thin', color: { argb: BORDER_COLOR } },
      right: { style: 'thin', color: { argb: BORDER_COLOR } },
    };
    if (column === 10 || column === 14) {
      cell.numFmt = MONEY_FORMAT;
      cell.alignment = { horizontal: 'right' };
    }
  });

  const differenceRow = sheet.addRow([
    '',
    '',
    '',
    'DIFERENCIA (consumo - cobrado)',
    '',
    '',
    '',
    '',
    '',
    totals.consumption_total - totals.charged_total,
    '',
    '',
    '',
    '',
    '',
    '',
    '',
    '',
    '',
  ]);
  differenceRow.height = 20;
  differenceRow.getCell(4).font = {
    name: 'Calibri',
    size: 10,
    italic: true,
    color: { argb: 'FF5C564E' },
  };
  differenceRow.getCell(10).numFmt = MONEY_FORMAT;
  differenceRow.getCell(10).font = {
    name: 'Calibri',
    size: 10,
    bold: true,
    color: { argb: 'FF8C4A32' },
  };

  sheet.autoFilter = {
    from: { row: 4, column: 1 },
    to: { row: 4, column: headers.length },
  };

  const buffer = await workbook.xlsx.writeBuffer();
  const blob = new Blob([buffer as unknown as BlobPart], {
    type: 'application/vnd.openxmlformats-officedocument.spreadsheetml.sheet',
  });
  const url = URL.createObjectURL(blob);
  const link = document.createElement('a');
  link.href = url;
  link.download = `reporte-pases_${dateFrom}_${dateTo}.xlsx`;
  document.body.appendChild(link);
  link.click();
  link.remove();
  URL.revokeObjectURL(url);
}
