//! A one-page, text-only PDF: enough for a printable report card without pulling in a PDF library.

use std::io::Write;

#[derive(Default)]
pub struct Pdf {
    content: Vec<u8>,
}

impl Pdf {
    pub fn text(&mut self, x: i32, y: i32, size: i32, bold: bool, text: &str) -> &mut Self {
        let font = if bold { "F2" } else { "F1" };
        let _ = write!(self.content, "BT /{font} {size} Tf {x} {y} Td (");
        self.content.extend(encode(text));
        self.content.extend(b") Tj ET\n");
        self
    }

    pub fn line(&mut self, x1: i32, y: i32, x2: i32) -> &mut Self {
        let _ = writeln!(self.content, "0.5 w {x1} {y} m {x2} {y} l S");
        self
    }

    pub fn render(&self) -> Vec<u8> {
        let font =
            |name: &str| format!("<< /Type /Font /Subtype /Type1 /BaseFont /{name} /Encoding /WinAnsiEncoding >>");
        let mut contents = format!("<< /Length {} >>\nstream\n", self.content.len()).into_bytes();
        contents.extend(&self.content);
        contents.extend(b"endstream");

        let objects = [
            b"<< /Type /Catalog /Pages 2 0 R >>".to_vec(),
            b"<< /Type /Pages /Kids [3 0 R] /Count 1 >>".to_vec(),
            b"<< /Type /Page /Parent 2 0 R /MediaBox [0 0 612 792] /Resources << /Font << /F1 4 0 R /F2 5 0 R >> >> /Contents 6 0 R >>".to_vec(),
            font("Helvetica").into_bytes(),
            font("Helvetica-Bold").into_bytes(),
            contents,
        ];

        let mut out = b"%PDF-1.4\n".to_vec();
        let mut offsets = Vec::with_capacity(objects.len());
        for (number, object) in objects.iter().enumerate() {
            offsets.push(out.len());
            let _ = writeln!(out, "{} 0 obj", number + 1);
            out.extend(object);
            out.extend(b"\nendobj\n");
        }

        let xref = out.len();
        let _ = write!(out, "xref\n0 {}\n0000000000 65535 f \n", objects.len() + 1);
        for offset in offsets {
            let _ = writeln!(out, "{offset:010} 00000 n ");
        }
        let _ = write!(
            out,
            "trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{xref}\n%%EOF\n",
            objects.len() + 1
        );

        out
    }
}

/// Text goes into the page as WinAnsi bytes, with the delimiters a name could use to break out of the string escaped.
fn encode(text: &str) -> Vec<u8> {
    let mut bytes = Vec::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '(' | ')' | '\\' => bytes.extend([b'\\', c as u8]),
            ' '..='~' | '\u{a0}'..='\u{ff}' => bytes.push(c as u32 as u8),
            _ => bytes.push(b'?'),
        }
    }
    bytes
}
