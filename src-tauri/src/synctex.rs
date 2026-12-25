//! Đọc file .synctex.gz. TinyTeX không kèm lệnh `synctex` nên phải tự đọc.

use serde::Serialize;
use std::collections::HashMap;
use std::io::Read;
use std::path::Path;

#[derive(Serialize, Debug, Clone, Copy, PartialEq)]
pub struct PdfPos {
    pub page: u32,
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

#[derive(Serialize, Debug, PartialEq)]
pub struct SrcPos {
    pub path: String,
    pub line: u32,
}

struct HBox {
    rect: PdfPos,
    tag: u32,
    line: u32,
}

/// Một điểm trong trang: chữ, khoảng trắng, công thức.
struct Leaf {
    tag: u32,
    line: u32,
    x: f64,
    hbox: usize,
}

#[derive(Default)]
pub struct SyncTex {
    inputs: HashMap<u32, String>,
    boxes: Vec<HBox>,
    leaves: Vec<Leaf>,
}

pub fn load(file: &Path, root: &Path) -> Result<SyncTex, String> {
    let gz = std::fs::File::open(file).map_err(|_| "Hãy biên dịch trước khi nhảy".to_string())?;
    let mut bytes = Vec::new();
    flate2::read::GzDecoder::new(gz)
        .read_to_end(&mut bytes)
        .map_err(|e| format!("Không đọc được SyncTeX: {e}"))?;
    let mut sync = parse(&String::from_utf8_lossy(&bytes), root);
    sync.inputs.retain(|_, path| match crate::project::real_path(root, path) {
        Some(real) => {
            *path = real;
            true
        }
        None => false,
    });
    Ok(sync)
}

pub fn parse(text: &str, root: &Path) -> SyncTex {
    let mut out = SyncTex::default();
    let (mut unit, mut mag) = (1.0, 1000.0);
    let (mut x_off, mut y_off) = (0.0, 0.0);
    let mut page = 0;
    let mut last_v = 0.0;
    // Mỗi '[' hoặc '(' đẩy một mục để ']' và ')' đóng đúng cặp.
    let mut stack: Vec<Option<usize>> = Vec::new();
    let mut in_form = false;

    for line in text.lines() {
        if let Some(rest) = line.strip_prefix("Input:") {
            if let Some((tag, path)) = rest.split_once(':')
                && let (Ok(tag), Some(path)) = (tag.parse(), relative(path, root))
            {
                out.inputs.insert(tag, path);
            }
            continue;
        }
        let header = |name: &str| line.strip_prefix(name).and_then(|v| v.trim().parse::<f64>().ok());
        if let Some(v) = header("Unit:") {
            unit = v;
        } else if let Some(v) = header("Magnification:") {
            mag = v;
        } else if let Some(v) = header("X Offset:") {
            x_off = v;
        } else if let Some(v) = header("Y Offset:") {
            y_off = v;
        }
        let Some(kind) = line.chars().next().filter(char::is_ascii) else { continue };
        let body = &line[1..];
        match kind {
            '{' => {
                page = body.parse().unwrap_or(0);
                stack.clear();
            }
            '}' => page = 0,
            // Nội dung form (hình nhúng) dùng toạ độ riêng, không thuộc trang nào.
            '<' => in_form = true,
            '>' => in_form = false,
            _ if page == 0 || in_form => {}
            ']' | ')' => {
                stack.pop();
            }
            '[' | '(' | 'h' | 'v' | 'x' | 'k' | 'g' | '$' | 'r' => {
                let Some((tag, src_line, nums)) = record(body, &mut last_v) else {
                    if matches!(kind, '[' | '(') {
                        stack.push(None);
                    }
                    continue;
                };
                // sp → điểm PDF (1/72 inch)
                let pt = |v: f64| v * unit * mag / 1000.0 / 65536.0 / 72.27 * 72.0;
                let (x, y) = (pt(nums[0]) + pt(x_off), pt(nums[1]) + pt(y_off));
                match kind {
                    '[' => stack.push(None),
                    '(' => {
                        let (w, h, d) = (pt(nums[2]), pt(nums[3]), pt(nums[4]));
                        let rect = PdfPos { page, x: x.min(x + w), y: y - h, w: w.abs(), h: h + d };
                        out.boxes.push(HBox { rect, tag, line: src_line });
                        stack.push(Some(out.boxes.len() - 1));
                    }
                    _ => {
                        if let Some(hbox) = stack.iter().rev().flatten().next() {
                            out.leaves.push(Leaf { tag, line: src_line, x, hbox: *hbox });
                        }
                    }
                }
            }
            _ => {}
        }
    }
    out
}

/// "tag,line[,col]:h,v[:W[,H,D]]"; v là "=" nghĩa là giống bản ghi trước.
fn record(body: &str, last_v: &mut f64) -> Option<(u32, u32, [f64; 5])> {
    let mut parts = body.split(':');
    let mut link = parts.next()?.split(',');
    let (tag, line) = (link.next()?.parse().ok()?, link.next()?.parse().ok()?);
    let (h, v) = parts.next()?.split_once(',')?;
    if v != "=" {
        *last_v = v.parse().ok()?;
    }
    let mut nums = [h.parse().ok()?, *last_v, 0.0, 0.0, 0.0];
    for (slot, size) in nums[2..].iter_mut().zip(parts.next().unwrap_or("").split(',')) {
        *slot = size.parse().unwrap_or(0.0);
    }
    Some((tag, line, nums))
}

/// Đường dẫn trong project, hoặc None nếu là file của bộ TeX.
fn relative(path: &str, root: &Path) -> Option<String> {
    // "C:/.../d?/./main.tex": phần trước "/./" là thư mục project, có thể đã sai dấu.
    let path = path.split_once("/./").map_or(path, |(_, rel)| rel);
    let tidy = |p: &str| {
        p.replace('\\', "/")
            .split('/')
            .enumerate()
            .filter(|(i, s)| *s != "." && (*i == 0 || !s.is_empty()))
            .map(|(_, s)| s)
            .collect::<Vec<_>>()
            .join("/")
    };
    let (path, root) = (tidy(path), tidy(&root.to_string_lossy()) + "/");
    let absolute = path.starts_with('/') || path.get(1..2) == Some(":");
    let rel = if !absolute {
        path
    } else {
        let head = path.get(..root.len())?;
        let same = if cfg!(windows) {
            head.to_lowercase() == root.to_lowercase()
        } else {
            head == root
        };
        same.then(|| path[root.len()..].to_string())?
    };
    (!rel.is_empty() && !rel.starts_with("..") && !rel.starts_with(".muctex/")).then_some(rel)
}

impl SyncTex {
    pub fn forward(&self, path: &str, line: u32) -> Option<PdfPos> {
        let ours = |tag: u32| self.inputs.get(&tag).is_some_and(|p| p == path);
        // Dòng trống hay chú thích không có vị trí: lấy dòng gần nhất, ưu tiên phía dưới.
        let rank = |l: u32| if l >= line { (l - line, 0) } else { (line - l, 1) };
        let leaf = self
            .leaves
            .iter()
            .filter(|l| ours(l.tag))
            .min_by_key(|l| rank(l.line))
            .map(|l| (rank(l.line), l.hbox));
        let hbox = self
            .boxes
            .iter()
            .enumerate()
            .filter(|(_, b)| ours(b.tag))
            .min_by_key(|(_, b)| rank(b.line))
            .map(|(i, b)| (rank(b.line), i));
        let best = match (leaf, hbox) {
            (Some(l), Some(b)) => Some(if l.0 <= b.0 { l.1 } else { b.1 }),
            (l, b) => l.or(b).map(|v| v.1),
        };
        best.map(|i| self.boxes[i].rect)
    }

    pub fn inverse(&self, page: u32, x: f64, y: f64) -> Option<SrcPos> {
        // Khoảng cách từ điểm bấm tới hộp; bên trong hộp là 0 thì chọn hộp nhỏ nhất.
        let gap = |v: f64, from: f64, size: f64| (from - v).max(v - from - size).max(0.0);
        let score = |i: usize| {
            let r = &self.boxes[i].rect;
            (gap(y, r.y, r.h) * 4.0 + gap(x, r.x, r.w), r.w * r.h)
        };
        let leaf = self
            .leaves
            .iter()
            .filter(|l| self.boxes[l.hbox].rect.page == page && self.inputs.contains_key(&l.tag))
            .min_by(|a, b| {
                let key = |l: &Leaf| {
                    let (distance, area) = score(l.hbox);
                    [distance, area, (l.x - x).abs()]
                };
                let (a, b) = (key(a), key(b));
                a.partial_cmp(&b).unwrap_or(std::cmp::Ordering::Equal)
            })?;
        Some(SrcPos { path: self.inputs[&leaf.tag].clone(), line: leaf.line })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = "SyncTeX Version:1\nInput:1:D:/thi/./de.tex\nInput:2:c:/tl/article.cls\nInput:3:./cau-hoi/a.tex\nOutput:pdf\nMagnification:1000\nUnit:1\nX Offset:0\nY Offset:0\nContent:\n!10\n{1\n[2,9:0,0:0,0,0\n(1,10:4736286,9472573:9472573,657818,0\nx1,10:4736286,=\ng3,2:9472573,=\n)\n(3,7:4736286,18945146:9472573,657818,0\nx3,7:4736286,=\n)\n]\n}1\nPostamble:\n";

    #[test]
    fn both_ways() {
        let root = if cfg!(windows) { "d:\\thi" } else { "D:/thi" };
        let s = parse(SAMPLE, Path::new(root));
        assert_eq!(s.inputs.len(), 2, "bỏ qua file của bộ TeX");
        let p = s.forward("de.tex", 10).unwrap();
        assert_eq!(p.page, 1);
        assert!((p.x - 72.0).abs() < 0.01 && (p.y + p.h - 144.0).abs() < 0.01, "{p:?}");
        assert_eq!(s.forward("cau-hoi/a.tex", 5).unwrap().y, s.forward("cau-hoi/a.tex", 7).unwrap().y);
        assert_eq!(s.forward("khac.tex", 1), None);
        let at = |x, y| s.inverse(1, x, y).unwrap();
        assert_eq!(at(74.0, 140.0), SrcPos { path: "de.tex".into(), line: 10 });
        assert_eq!(at(150.0, 140.0), SrcPos { path: "cau-hoi/a.tex".into(), line: 2 });
        assert_eq!(at(74.0, 300.0), SrcPos { path: "cau-hoi/a.tex".into(), line: 7 });
        assert_eq!(s.inverse(2, 0.0, 0.0), None);
    }
}
