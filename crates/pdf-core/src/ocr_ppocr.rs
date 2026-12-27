//! مشغّل PP-OCRv5 للخط العربي داخل pdf-core خلف ميزة ocr.
//! النماذج اختيارية خارج الثنائي وتُكتشف من مجلد النماذج المحلي فقط.

use crate::ocr::OcrWord;
use crate::{PdfError, Result};
use std::path::{Path, PathBuf};

/// اسم ملف نموذج الكشف المشترك داخل مجلد النماذج.
pub const PPOCR_DET_MODEL_FILE: &str = "PP-OCRv5_mobile_det.onnx";
/// اسم ملف حزمة التعرّف العربية داخل مجلد النماذج.
pub const PPOCR_ARABIC_REC_MODEL_FILE: &str = "arabic_PP-OCRv5_mobile_rec.onnx";
/// موضع روابط وبصمات حزم ocr-models-v1 عند صدورها من المؤلف (مرحلة لاحقة).
/// تُملأ بأزواج (اسم الملف، SHA-256) قبل تفعيل زر التنزيل، وهي فارغة الآن عمداً.
pub const PPOCR_PACK_SHA256: &[(&str, &str)] = &[];

// معلمات الكاشف المقاسة على صفحات عربية (BENCHMARK 2026-12-27).
const DET_LIMIT_SIDE_LEN: f32 = 1600.0;
const DET_THRESH: f32 = 0.3;
const DET_BOX_THRESH: f32 = 0.6;
const DET_UNCLIP_RATIO: f32 = 1.8;
const REC_HEIGHT: u32 = 48;

/// قاموس التعرّف العربي الرسمي: 747 حرفاً كما في inference.yml للنموذج.
const ARABIC_DICT: [&str; 747] = [
    "!", "\"", "#", "$", "%", "&", "'", "(", ")", "*", "+", ",", "-", ".", "/", "0", "1", "2", "3",
    "4", "5", "6", "7", "8", "9", ":", ";", "<", "=", ">", "?", "A", "B", "C", "D", "E", "F", "G",
    "H", "I", "J", "K", "L", "M", "N", "O", "P", "Q", "R", "S", "T", "U", "V", "W", "X", "Y", "Z",
    "[", "]", "_", "`", "a", "b", "c", "d", "e", "f", "g", "h", "i", "j", "k", "l", "m", "n", "o",
    "p", "q", "r", "s", "t", "u", "v", "w", "x", "y", "z", "©", "‥", "{", "}", "\\", "|", "@", "^",
    "~", "÷", "∕", "∙", "⋅", "·", "±", "∓", "∩", "∪", "□", "←", "↔", "⇒", "⇐", "⇔", "∀", "∃", "∄",
    "∴", "∵", "∝", "∞", "⊥", "∟", "∠", "∡", "∢", "′", "″", "∥", "⊾", "⊿", "∂", "∫", "∬", "∭", "∮",
    "∯", "∰", "∑", "∏", "√", "∛", "∜", "∱", "∲", "∳", "∶", "∷", "∼", "®", "℉", "Ω", "℧", "Å", "⌀",
    "ℏ", "⅀", "⍺", "⍵", "¢", "€", "£", "¥", "₿", "Ⅰ", "Ⅱ", "Ⅲ", "Ⅳ", "Ⅴ", "Ⅵ", "Ⅶ", "Ⅷ", "Ⅸ", "Ⅹ",
    "Ⅺ", "Ⅻ", "ⅰ", "ⅱ", "ⅲ", "ⅳ", "ⅴ", "ⅵ", "ⅶ", "ⅷ", "ⅸ", "ⅹ", "ⅺ", "ⅻ", "➀", "➁", "➂", "➃", "➄",
    "➅", "➆", "➇", "➈", "➉", "➊", "➋", "➌", "➍", "➎", "➏", "➐", "➑", "➒", "➓", "❶", "❷", "❸", "❹",
    "❺", "❻", "❼", "❽", "❾", "❿", "①", "②", "③", "④", "⑤", "⑥", "⑦", "⑧", "⑨", "⑩", "●", "▶", "𝑢",
    "︽", "–", "﹥", "𝜓", "•", "∋", "ƒ", "०", "⬆", "Ạ", "◀", "", "▫", "︾", "À", "Á", "Â", "Ã",
    "Ä", "Å", "Æ", "Ç", "È", "É", "Ê", "Ë", "Ì", "Í", "Î", "Ï", "Ð", "Ñ", "Ò", "Ó", "Ô", "Õ", "Ö",
    "Ø", "Ù", "Ú", "Û", "Ü", "Ý", "Þ", "à", "á", "â", "ã", "ä", "å", "æ", "ç", "è", "é", "ê", "ë",
    "ì", "í", "î", "ï", "ð", "ñ", "ò", "ó", "ô", "õ", "ö", "ø", "ù", "ú", "û", "ü", "ý", "þ", "ÿ",
    "¡", "¤", "¦", "§", "¨", "ª", "«", "¬", "¯", "°", "²", "³", "´", "µ", "¶", "¸", "¹", "º", "»",
    "¼", "½", "¾", "¿", "×", "‐", "‑", "‒", "—", "―", "‖", "‗", "‘", "’", "‚", "‛", "“", "”", "„",
    "‟", "†", "‡", "‣", "․", "…", "‧", "‰", "‴", "‵", "‶", "‷", "‸", "‹", "›", "※", "‼", "‽", "‾",
    "₤", "₡", "₹", "−", "∖", "∗", "≈", "≠", "≡", "≤", "≥", "⊂", "⊃", "↑", "→", "↓", "↕", "™", "Ω",
    "℮", "∆", "✓", "✗", "✘", "▪", "◼", "✔", "✕", "☑", "☒", "№", "₽", "₴", "Α", "α", "Β", "β", "Γ",
    "γ", "Δ", "δ", "Ε", "ε", "Ζ", "ζ", "Η", "η", "Θ", "θ", "Ι", "ι", "Κ", "κ", "Λ", "λ", "Μ", "μ",
    "Ν", "ν", "Ξ", "ξ", "Ο", "ο", "Π", "π", "Ρ", "ρ", "Σ", "σ", "ς", "Τ", "τ", "Υ", "υ", "Φ", "φ",
    "Χ", "χ", "Ψ", "ψ", "ω", "ـ", "،", "؍", "؎", "؏", "ؐ", "ؑ", "ؒ", "ؓ", "ؔ", "ؕ", "ؖ", "ؗ", "ؘ", "ؙ", "ؚ",
    "؛", "؞", "؟", "ء", "آ", "أ", "ؤ", "إ", "ئ", "ا", "ب", "ة", "ت", "ث", "ج", "ح", "خ", "د", "ذ",
    "ر", "ز", "س", "ش", "ص", "ض", "ط", "ظ", "ع", "غ", "ف", "ق", "ك", "ل", "م", "ن", "ه", "و", "ى",
    "ي", "ً", "ٌ", "ٍ", "َ", "ُ", "ِ", "ّ", "ْ", "ٓ", "ٔ", "ٕ", "ٖ", "ٗ", "ٚ", "ٛ", "ٜ", "ٝ", "ٞ", "ٟ", "ٰ", "ٱ", "ٲ",
    "ٳ", "ٴ", "ٵ", "ٶ", "ٷ", "ٸ", "ٹ", "ٺ", "ٻ", "ټ", "ٽ", "پ", "ٿ", "ڀ", "ځ", "ڂ", "ڃ", "ڄ", "څ",
    "چ", "ڇ", "ڈ", "ډ", "ڊ", "ڋ", "ڌ", "ڍ", "ڎ", "ڏ", "ڐ", "ڑ", "ڒ", "ړ", "ڔ", "ڕ", "ږ", "ڗ", "ژ",
    "ڙ", "ښ", "ڛ", "ڜ", "ڝ", "ڞ", "ڟ", "ڠ", "ڡ", "ڢ", "ڣ", "ڤ", "ڥ", "ڦ", "ڧ", "ڨ", "ک", "ڪ", "ګ",
    "ڬ", "ڭ", "ڮ", "گ", "ڰ", "ڱ", "ڲ", "ڳ", "ڴ", "ڵ", "ڶ", "ڷ", "ڸ", "ڹ", "ں", "ڻ", "ڼ", "ڽ", "ھ",
    "ڿ", "ۀ", "ہ", "ۂ", "ۃ", "ۄ", "ۅ", "ۆ", "ۇ", "ۈ", "ۉ", "ۊ", "ۋ", "ی", "ۍ", "ێ", "ۏ", "ې", "ۑ",
    "ے", "ۓ", "۔", "ە", "ۖ", "ۗ", "ۘ", "ۙ", "ۚ", "ۛ", "ۜ", "۞", "ۡ", "ۢ", "ۣ", "ۤ", "ۥ", "ۦ", "ۧ", "ۨ", "۩", "ۭ",
    "ۮ", "ۯ", "ݐ", "ݑ", "ݒ", "ݓ", "ݔ", "ݕ", "ݖ", "ݗ", "ݘ", "ݙ", "ݚ", "ݛ", "ݜ", "ݝ", "ݞ", "ݟ", "ݠ",
    "ݡ", "ݢ", "ݣ", "ݤ", "ݥ", "ݦ", "ݧ", "ݨ", "ݩ", "ݪ", "ݫ", "ݬ", "ݭ", "ݮ", "ݯ", "ݰ", "ݱ", "ݲ", "ݳ",
    "ݴ", "ݵ", "ݶ", "ݷ", "ݸ", "ݹ", "ݺ", "ݻ", "ݼ", "ݽ", "ݾ", "ݿ", "٠", "١", "٢", "٣", "٤", "٥", "٦",
    "٧", "٨", "٩", "٪", "٫", "٬", "۰", "۱", "۲", "۳", "۴", "۵", "۶", "۷", "۸", "۹", "ﭙ", "ﭚ", "ﭪ",
    "ﭭ", "ﭺ", "ﭽ", "ﷲ", "﷼", "٠", "١", "٢", "٣", "٤", "٥", "٦", "٧", "٨", "٩", "٪", "٫", "٬", "۰",
    "۱", "۲", "۳", "۴", "۵", "۶", "۷", "۸", "۹", "ﭙ", "ﭚ", "ﭪ", "ﭭ", "ﭺ", "ﭽ", "ﷲ", "﷼",
];

/// هل توجد حزمة PP-OCR العربية كاملة في هذا المجلد؟
pub fn has_ppocr_arabic_pack(dir: &Path) -> bool {
    dir.join(PPOCR_DET_MODEL_FILE).is_file() && dir.join(PPOCR_ARABIC_REC_MODEL_FILE).is_file()
}

/// إيجاد مجلد حزمة PP-OCR: صريح، ثم PAPERBAT_OCR_MODELS، ثم ocr-models بجانب التنفيذي.
pub fn resolve_ppocr_models_dir(explicit: Option<&Path>) -> Option<PathBuf> {
    if let Some(p) = explicit {
        return has_ppocr_arabic_pack(p).then(|| p.to_path_buf());
    }
    if let Some(env_dir) = std::env::var_os("PAPERBAT_OCR_MODELS") {
        let p = PathBuf::from(env_dir);
        if has_ppocr_arabic_pack(&p) {
            return Some(p);
        }
    }
    if let Ok(exe) = std::env::current_exe()
        && let Some(dir) = exe.parent()
    {
        let p = dir.join("ocr-models");
        if has_ppocr_arabic_pack(&p) {
            return Some(p);
        }
    }
    None
}

/// هل اللغة من لغات الخط العربي التي تخدمها هذه الحزمة؟
pub fn ppocr_supports_lang(lang: &str) -> bool {
    lang.split('+').all(|part| {
        let base = part.trim().to_ascii_lowercase();
        let base = base.split('-').next().unwrap_or("");
        matches!(
            base,
            "ar" | "ara" | "fa" | "fas" | "per" | "ur" | "urd" | "ckb" | "eng" | "en" | "auto" | ""
        )
    }) && lang.split('+').any(|part| {
        let base = part.trim().to_ascii_lowercase();
        let base = base.split('-').next().unwrap_or("");
        matches!(
            base,
            "ar" | "ara" | "fa" | "fas" | "per" | "ur" | "urd" | "ckb"
        )
    })
}

/// محرك PP-OCRv5: كاشف DB مشترك ومعرّف عربي، يعملان في rten بلا مكتبات جديدة.
#[cfg(feature = "ocr")]
use rten_tensor::{AsView, Layout};

#[cfg(feature = "ocr")]
pub struct PpOcrEngine {
    det: rten::Model,
    rec: rten::Model,
}

#[cfg(feature = "ocr")]
impl PpOcrEngine {
    /// تحميل نموذجي الكشف والتعرّف العربي من مجلد النماذج المحلي.
    pub fn load(model_dir: &Path) -> Result<Self> {
        let load = |name: &str| {
            let path = model_dir.join(name);
            if !path.is_file() {
                return Err(PdfError::InvalidInput(format!(
                    "Arabic OCR model pack not found: {}. Place {PPOCR_DET_MODEL_FILE} and {PPOCR_ARABIC_REC_MODEL_FILE} in the OCR models folder.",
                    path.display()
                )));
            }
            rten::Model::load_file(&path).map_err(|e| {
                PdfError::InvalidInput(format!("Could not load OCR model {}: {e}", path.display()))
            })
        };
        Ok(Self {
            det: load(PPOCR_DET_MODEL_FILE)?,
            rec: load(PPOCR_ARABIC_REC_MODEL_FILE)?,
        })
    }

    /// تعرّف صفحة كاملة: كشف أسطر، قصّ رباعي، مقاطع كلمات بترتيب RTL.
    pub fn recognize_rgb(&self, image: &image::RgbImage) -> Result<(String, Vec<OcrWord>)> {
        let quads = self.detect_lines(image)?;
        let (img_w, img_h) = (image.width().max(1) as f32, image.height().max(1) as f32);
        let mut lines = Vec::new();
        let mut words = Vec::new();
        for quad in &quads {
            let Some(crop) = quad_crop(image, quad) else {
                continue;
            };
            let (line_text, segs) = self.recognize_line_segmented(&crop)?;
            if line_text.trim().is_empty() {
                continue;
            }
            // صندوق السطر المحيط لتوزيع كلمات المقاطع على مواضع تقريبية.
            let (mut x0, mut y0, mut x1, mut y1) = (f32::MAX, f32::MAX, 0.0f32, 0.0f32);
            for p in quad {
                x0 = x0.min(p.0);
                y0 = y0.min(p.1);
                x1 = x1.max(p.0);
                y1 = y1.max(p.1);
            }
            let crop_w = crop.width().max(1) as f32;
            for (word, sx0, sx1) in segs {
                let wx = x0 + (x1 - x0) * (sx0 as f32 / crop_w);
                let ww = (x1 - x0) * ((sx1 - sx0) as f32 / crop_w);
                words.push(OcrWord {
                    text: word,
                    x: (wx / img_w).clamp(0.0, 1.0),
                    y: (y0 / img_h).clamp(0.0, 1.0),
                    width: (ww.max(1.0) / img_w).clamp(0.0, 1.0),
                    height: ((y1 - y0).max(1.0) / img_h).clamp(0.0, 1.0),
                    confidence: None,
                });
            }
            lines.push(line_text);
        }
        Ok((lines.join("\n"), words))
    }

    /// تشغيل كاشف DB وإرجاع رباعيات الأسطر مرتبة أعلى إلى أسفل.
    fn detect_lines(&self, image: &image::RgbImage) -> Result<Vec<[(f32, f32); 4]>> {
        let (w, h) = (image.width() as f32, image.height() as f32);
        let scale = DET_LIMIT_SIDE_LEN / w.max(h);
        let nw = ((w * scale / 32.0).round() as u32 * 32).max(32);
        let nh = ((h * scale / 32.0).round() as u32 * 32).max(32);
        let resized = resize_bilinear(image, nw, nh);
        // تطبيع ImageNet بترتيب BGR كما في إعداد النموذج الرسمي.
        let mean = [0.485f32, 0.456, 0.406];
        let std = [0.229f32, 0.224, 0.225];
        let mut data = vec![0.0f32; 3 * (nw * nh) as usize];
        for (i, px) in resized.pixels().enumerate() {
            for c in 0..3 {
                data[c * (nw * nh) as usize + i] = (px[2 - c] as f32 / 255.0 - mean[c]) / std[c];
            }
        }
        let input = rten_tensor::NdTensor::from_data([1, 3, nh as usize, nw as usize], data);
        let out: rten_tensor::Tensor<f32> = self
            .det
            .run_one(input.into(), None)
            .map_err(|e| PdfError::InvalidInput(format!("Arabic OCR detection failed: {e}")))?
            .try_into()
            .map_err(|_| PdfError::InvalidInput("Arabic OCR detector output is not f32".into()))?;
        let prob = out.to_vec();
        let (sx, sy) = (w / nw as f32, h / nh as f32);
        let mut quads = db_post_process(&prob, nw as usize, nh as usize);
        for quad in &mut quads {
            for p in quad.iter_mut() {
                p.0 *= sx;
                p.1 *= sy;
            }
        }
        quads.sort_by(|a, b| center_y(a).total_cmp(&center_y(b)));
        Ok(quads)
    }

    /// تعرّف سطر بمقاطع الكلمات من اليمين لليسار مع إصلاح اتجاه كل مقطع.
    fn recognize_line_segmented(
        &self,
        crop: &image::RgbImage,
    ) -> Result<(String, Vec<(String, u32, u32)>)> {
        let segs = word_segments(crop);
        if segs.is_empty() {
            let text = self.recognize_crop(crop)?;
            return Ok((text.clone(), vec![(text, 0, crop.width())]));
        }
        let mut words = Vec::new();
        for &(x0, x1) in segs.iter().rev() {
            let pad = 3u32;
            let sx0 = x0.saturating_sub(pad);
            let sx1 = (x1 + pad).min(crop.width());
            let sub = crop_columns(crop, sx0, sx1);
            let sub = trim_vertical_whitespace(&sub);
            let word = self.recognize_crop(&sub)?;
            let word = word.trim().to_string();
            if !word.is_empty() {
                words.push((word, x0, x1));
            }
        }
        let text = words
            .iter()
            .map(|w| w.0.as_str())
            .collect::<Vec<_>>()
            .join(" ");
        Ok((text, words))
    }

    /// تعرّف قصّة واحدة بالنموذج العربي وفك CTC ثم العكس إلى الترتيب المنطقي.
    fn recognize_crop(&self, crop: &image::RgbImage) -> Result<String> {
        if crop.width() == 0 || crop.height() == 0 {
            return Ok(String::new());
        }
        let nw = ((crop.width() as f32 * REC_HEIGHT as f32 / crop.height() as f32).round() as u32)
            .max(16);
        let resized = resize_bilinear(crop, nw, REC_HEIGHT);
        let mut data = vec![0.0f32; 3 * (nw * REC_HEIGHT) as usize];
        for (i, px) in resized.pixels().enumerate() {
            for c in 0..3 {
                data[c * (nw * REC_HEIGHT) as usize + i] = (px[2 - c] as f32 / 255.0 - 0.5) / 0.5;
            }
        }
        let input =
            rten_tensor::NdTensor::from_data([1, 3, REC_HEIGHT as usize, nw as usize], data);
        let out: rten_tensor::Tensor<f32> = self
            .rec
            .run_one(input.into(), None)
            .map_err(|e| PdfError::InvalidInput(format!("Arabic OCR recognition failed: {e}")))?
            .try_into()
            .map_err(|_| {
                PdfError::InvalidInput("Arabic OCR recognizer output is not f32".into())
            })?;
        let shape = out.shape().to_vec();
        let vals = out.to_vec();
        let (seq, classes) = if shape.len() == 3 {
            (shape[1], shape[2])
        } else {
            (0, 0)
        };
        Ok(visual_to_logical(&ctc_decode(&vals, seq, classes)))
    }
}

/// مركز الرباعية العمودي لفرز الأسطر أعلى إلى أسفل.
fn center_y(quad: &[(f32, f32); 4]) -> f32 {
    quad.iter().map(|p| p.1).sum::<f32>() / 4.0
}

/// معالجة DB اللاحقة: مكوّنات متصلة، مستطيل أدنى مساحة، توسعة unclip.
fn db_post_process(prob: &[f32], w: usize, h: usize) -> Vec<[(f32, f32); 4]> {
    let mut visited = vec![false; w * h];
    let mut quads = Vec::new();
    for start in 0..w * h {
        if visited[start] || prob[start] <= DET_THRESH {
            continue;
        }
        // تجميع مكوّن متصل واحد ببحث عرضي.
        let mut stack = vec![start];
        visited[start] = true;
        let mut points: Vec<(f32, f32)> = Vec::new();
        let mut score_sum = 0.0f32;
        while let Some(idx) = stack.pop() {
            let (x, y) = (idx % w, idx / w);
            points.push((x as f32, y as f32));
            score_sum += prob[idx];
            for (nx, ny) in [
                (x.wrapping_sub(1), y),
                (x + 1, y),
                (x, y.wrapping_sub(1)),
                (x, y + 1),
            ] {
                if nx < w && ny < h {
                    let nidx = ny * w + nx;
                    if !visited[nidx] && prob[nidx] > DET_THRESH {
                        visited[nidx] = true;
                        stack.push(nidx);
                    }
                }
            }
        }
        if points.len() < 3 || score_sum / points.len() as f32 <= DET_BOX_THRESH {
            continue;
        }
        let Some(rect) = min_area_rect(&points) else {
            continue;
        };
        let (rw, rh) = rect_size(&rect);
        if rw.min(rh) < 3.0 {
            continue;
        }
        // توسعة unclip: مسافة = المساحة × النسبة ÷ المحيط، على كل جهة.
        let dist = (rw * rh * DET_UNCLIP_RATIO) / (2.0 * (rw + rh)).max(1e-6);
        let expanded = expand_rect(&rect, dist);
        let (ew, eh) = rect_size(&expanded);
        if ew.min(eh) < 5.0 {
            continue;
        }
        quads.push(order_quad(expanded));
        if quads.len() >= 1000 {
            break;
        }
    }
    quads
}

/// الغلاف المحدّب لنقاط المكوّن بخوارزمية سلسلة أحادية.
fn convex_hull(points: &[(f32, f32)]) -> Vec<(f32, f32)> {
    let mut pts: Vec<(f32, f32)> = points.to_vec();
    pts.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.total_cmp(&b.1)));
    pts.dedup();
    if pts.len() <= 1 {
        return pts;
    }
    let cross = |o: (f32, f32), a: (f32, f32), b: (f32, f32)| {
        (a.0 - o.0) * (b.1 - o.1) - (a.1 - o.1) * (b.0 - o.0)
    };
    let mut lower: Vec<(f32, f32)> = Vec::new();
    for &p in &pts {
        while lower.len() >= 2 && cross(lower[lower.len() - 2], lower[lower.len() - 1], p) <= 0.0 {
            lower.pop();
        }
        lower.push(p);
    }
    let mut upper: Vec<(f32, f32)> = Vec::new();
    for &p in pts.iter().rev() {
        while upper.len() >= 2 && cross(upper[upper.len() - 2], upper[upper.len() - 1], p) <= 0.0 {
            upper.pop();
        }
        upper.push(p);
    }
    lower.pop();
    upper.pop();
    lower.extend(upper);
    lower
}

/// أصغر مستطيل مائل يحوي النقاط، بتدوير على حواف الغلاف المحدّب.
fn min_area_rect(points: &[(f32, f32)]) -> Option<[(f32, f32); 4]> {
    // تخفيف النقاط الكثيفة حتى لا يثقل الغلاف على الصفحات الكبيرة.
    let step = (points.len() / 4000).max(1);
    let sampled: Vec<(f32, f32)> = points.iter().step_by(step).copied().collect();
    let hull = convex_hull(&sampled);
    if hull.len() < 2 {
        return None;
    }
    let mut best: Option<(f32, [(f32, f32); 4])> = None;
    for i in 0..hull.len() {
        let a = hull[i];
        let b = hull[(i + 1) % hull.len()];
        let angle = (b.1 - a.1).atan2(b.0 - a.0);
        let (sin, cos) = angle.sin_cos();
        let (mut min_x, mut min_y, mut max_x, mut max_y) = (f32::MAX, f32::MAX, f32::MIN, f32::MIN);
        for &p in &hull {
            let rx = p.0 * cos + p.1 * sin;
            let ry = -p.0 * sin + p.1 * cos;
            min_x = min_x.min(rx);
            min_y = min_y.min(ry);
            max_x = max_x.max(rx);
            max_y = max_y.max(ry);
        }
        let area = (max_x - min_x) * (max_y - min_y);
        if best.as_ref().is_none_or(|(ba, _)| area < *ba) {
            let corners = [
                (min_x, min_y),
                (max_x, min_y),
                (max_x, max_y),
                (min_x, max_y),
            ];
            let rect = corners.map(|(rx, ry)| (rx * cos - ry * sin, rx * sin + ry * cos));
            best = Some((area, rect));
        }
    }
    best.map(|(_, r)| r)
}

/// طولا ضلعي المستطيل المائل.
fn rect_size(rect: &[(f32, f32); 4]) -> (f32, f32) {
    let d = |a: (f32, f32), b: (f32, f32)| ((a.0 - b.0).powi(2) + (a.1 - b.1).powi(2)).sqrt();
    (d(rect[0], rect[1]), d(rect[1], rect[2]))
}

/// توسعة المستطيل المائل بمسافة ثابتة من كل جهة حول مركزه.
fn expand_rect(rect: &[(f32, f32); 4], dist: f32) -> [(f32, f32); 4] {
    let cx = rect.iter().map(|p| p.0).sum::<f32>() / 4.0;
    let cy = rect.iter().map(|p| p.1).sum::<f32>() / 4.0;
    let (rw, rh) = rect_size(rect);
    let (sx, sy) = (
        (rw + 2.0 * dist) / rw.max(1e-6),
        (rh + 2.0 * dist) / rh.max(1e-6),
    );
    // محاور المستطيل المحلية من ضلعيه الأولين.
    let ux = (
        (rect[1].0 - rect[0].0) / rw.max(1e-6),
        (rect[1].1 - rect[0].1) / rw.max(1e-6),
    );
    let uy = (
        (rect[3].0 - rect[0].0) / rh.max(1e-6),
        (rect[3].1 - rect[0].1) / rh.max(1e-6),
    );
    rect.map(|p| {
        let dx = p.0 - cx;
        let dy = p.1 - cy;
        let lx = dx * ux.0 + dy * ux.1;
        let ly = dx * uy.0 + dy * uy.1;
        (
            cx + ux.0 * lx * sx + uy.0 * ly * sy,
            cy + ux.1 * lx * sx + uy.1 * ly * sy,
        )
    })
}

/// ترتيب زوايا الرباعية: أعلى-يسار، أعلى-يمين، أسفل-يمين، أسفل-يسار.
fn order_quad(quad: [(f32, f32); 4]) -> [(f32, f32); 4] {
    let mut tl = quad[0];
    let mut br = quad[0];
    let mut tr = quad[0];
    let mut bl = quad[0];
    for p in quad {
        if p.0 + p.1 < tl.0 + tl.1 {
            tl = p;
        }
        if p.0 + p.1 > br.0 + br.1 {
            br = p;
        }
        if p.0 - p.1 > tr.0 - tr.1 {
            tr = p;
        }
        if p.0 - p.1 < bl.0 - bl.1 {
            bl = p;
        }
    }
    [tl, tr, br, bl]
}

/// قصّ الرباعية المائلة إلى صورة مستقيمة بتحويل منظوري ثنائي الخطية.
fn quad_crop(image: &image::RgbImage, quad: &[(f32, f32); 4]) -> Option<image::RgbImage> {
    let d = |a: (f32, f32), b: (f32, f32)| ((a.0 - b.0).powi(2) + (a.1 - b.1).powi(2)).sqrt();
    let w = d(quad[0], quad[1]).max(d(quad[3], quad[2])).round() as u32;
    let h = d(quad[0], quad[3]).max(d(quad[1], quad[2])).round() as u32;
    if w < 4 || h < 4 {
        return None;
    }
    let mut out = image::RgbImage::new(w, h);
    for y in 0..h {
        let v = y as f32 / (h - 1).max(1) as f32;
        for x in 0..w {
            let u = x as f32 / (w - 1).max(1) as f32;
            // استيفاء ثنائي على الرباعية (يكفي لزوايا الأسطر الصغيرة).
            let top = (
                quad[0].0 + (quad[1].0 - quad[0].0) * u,
                quad[0].1 + (quad[1].1 - quad[0].1) * u,
            );
            let bot = (
                quad[3].0 + (quad[2].0 - quad[3].0) * u,
                quad[3].1 + (quad[2].1 - quad[3].1) * u,
            );
            let px = top.0 + (bot.0 - top.0) * v;
            let py = top.1 + (bot.1 - top.1) * v;
            out.put_pixel(x, y, sample_bilinear(image, px, py));
        }
    }
    Some(out)
}

/// أخذ عينة لون باستيفاء ثنائي الخطية مع حصر الإحداثيات داخل الصورة.
fn sample_bilinear(image: &image::RgbImage, x: f32, y: f32) -> image::Rgb<u8> {
    let max_x = (image.width() - 1) as f32;
    let max_y = (image.height() - 1) as f32;
    let x = x.clamp(0.0, max_x);
    let y = y.clamp(0.0, max_y);
    let (x0, y0) = (x.floor() as u32, y.floor() as u32);
    let (x1, y1) = (
        (x0 + 1).min(image.width() - 1),
        (y0 + 1).min(image.height() - 1),
    );
    let (fx, fy) = (x - x0 as f32, y - y0 as f32);
    let mut rgb = [0u8; 3];
    for c in 0..3 {
        let v = image.get_pixel(x0, y0)[c] as f32 * (1.0 - fx) * (1.0 - fy)
            + image.get_pixel(x1, y0)[c] as f32 * fx * (1.0 - fy)
            + image.get_pixel(x0, y1)[c] as f32 * (1.0 - fx) * fy
            + image.get_pixel(x1, y1)[c] as f32 * fx * fy;
        rgb[c] = v.round().clamp(0.0, 255.0) as u8;
    }
    image::Rgb(rgb)
}

/// تغيير حجم الصورة باستيفاء ثنائي الخطية بلا مكتبات إضافية.
fn resize_bilinear(image: &image::RgbImage, nw: u32, nh: u32) -> image::RgbImage {
    if image.width() == nw && image.height() == nh {
        return image.clone();
    }
    let mut out = image::RgbImage::new(nw, nh);
    let sx = image.width() as f32 / nw as f32;
    let sy = image.height() as f32 / nh as f32;
    for y in 0..nh {
        for x in 0..nw {
            out.put_pixel(
                x,
                y,
                sample_bilinear(
                    image,
                    (x as f32 + 0.5) * sx - 0.5,
                    (y as f32 + 0.5) * sy - 0.5,
                ),
            );
        }
    }
    out
}

/// مقاطع كلمات السطر بإسقاط عمودي: فجوات فارغة واسعة تفصل الكلمات.
fn word_segments(crop: &image::RgbImage) -> Vec<(u32, u32)> {
    let (w, h) = (crop.width(), crop.height());
    let mut col_ink = vec![false; w as usize];
    for x in 0..w {
        col_ink[x as usize] = (0..h).any(|y| {
            let p = crop.get_pixel(x, y);
            (p[0] as u32 + p[1] as u32 + p[2] as u32) / 3 < 180
        });
    }
    let mut segs: Vec<(u32, u32)> = Vec::new();
    let mut start: Option<u32> = None;
    let mut gap = 0u32;
    for (x, &ink) in col_ink.iter().enumerate() {
        let x = x as u32;
        if ink {
            if start.is_none() {
                start = Some(x);
            }
            gap = 0;
        } else if let Some(s) = start {
            gap += 1;
            if gap >= 8 {
                segs.push((s, x - gap + 1));
                start = None;
                gap = 0;
            }
        }
    }
    if let Some(s) = start {
        segs.push((s, w - gap));
    }
    // دمج الشظايا الصغيرة (نقاط وتشكيل) في جيرانها.
    let mut merged: Vec<(u32, u32)> = Vec::new();
    for s in segs {
        if let Some(last) = merged.last_mut()
            && s.1 - s.0 < 6
            && s.0.saturating_sub(last.1) < 30
        {
            last.1 = s.1;
        } else {
            merged.push(s);
        }
    }
    merged
}

/// قصّ أعمدة من صورة السطر لمقطع كلمة واحد.
fn crop_columns(crop: &image::RgbImage, x0: u32, x1: u32) -> image::RgbImage {
    let mut out = image::RgbImage::new((x1 - x0).max(1), crop.height());
    for y in 0..crop.height() {
        for x in x0..x1 {
            out.put_pixel(x - x0, y, *crop.get_pixel(x, y));
        }
    }
    out
}

/// تشذيب الفراغ العمودي حول الحبر لأن المعرّف حساس لإحكام القصّ.
fn trim_vertical_whitespace(crop: &image::RgbImage) -> image::RgbImage {
    let rows: Vec<u32> = (0..crop.height())
        .filter(|&y| {
            (0..crop.width()).any(|x| {
                let p = crop.get_pixel(x, y);
                (p[0] as u32 + p[1] as u32 + p[2] as u32) / 3 < 180
            })
        })
        .collect();
    let (Some(&first), Some(&last)) = (rows.first(), rows.last()) else {
        return crop.clone();
    };
    let y0 = first.saturating_sub(2);
    let y1 = (last + 3).min(crop.height());
    let mut out = image::RgbImage::new(crop.width(), (y1 - y0).max(1));
    for y in y0..y1 {
        for x in 0..crop.width() {
            out.put_pixel(x, y - y0, *crop.get_pixel(x, y));
        }
    }
    out
}

/// فك CTC جشع: إسقاط الفراغ والتكرارات المتتالية من أصناف النموذج.
fn ctc_decode(vals: &[f32], seq: usize, classes: usize) -> String {
    let mut out = String::new();
    let mut prev: Option<usize> = None;
    for t in 0..seq {
        let row = &vals[t * classes..(t + 1) * classes];
        let best = row
            .iter()
            .enumerate()
            .max_by(|a, b| a.1.total_cmp(b.1))
            .map(|(i, _)| i)
            .unwrap_or(0);
        if Some(best) != prev && best != 0 {
            if best <= ARABIC_DICT.len() {
                out.push_str(ARABIC_DICT[best - 1]);
            } else {
                out.push(' ');
            }
        }
        prev = Some(best);
    }
    out
}

/// هل الحرف من مقطع يسار-إلى-يمين (أرقام ولاتيني) يبقى بصرياً كما هو؟
fn is_ltr_run_char(c: char) -> bool {
    c.is_ascii_alphanumeric()
        || matches!(
            c,
            '@' | '.' | ',' | '_' | '%' | '+' | '-' | '/' | ':' | '،' | '٫' | '٬'
        )
        || ('\u{0660}'..='\u{0669}').contains(&c)
        || ('\u{06F0}'..='\u{06F9}').contains(&c)
}

/// عكس الفك البصري إلى ترتيب منطقي مع إعادة عكس مقاطع الأرقام واللاتيني.
pub fn visual_to_logical(s: &str) -> String {
    let rev: Vec<char> = s.chars().rev().collect();
    let mut out: Vec<char> = Vec::with_capacity(rev.len());
    let mut i = 0;
    while i < rev.len() {
        if is_ltr_run_char(rev[i]) {
            let start = i;
            while i < rev.len() && is_ltr_run_char(rev[i]) {
                i += 1;
            }
            out.extend(rev[start..i].iter().rev());
        } else {
            out.push(rev[i]);
            i += 1;
        }
    }
    out.into_iter().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dictionary_has_747_entries() {
        assert_eq!(ARABIC_DICT.len(), 747);
    }

    #[test]
    fn visual_to_logical_reverses_arabic_and_keeps_digits() {
        // بصري: كلمة عربية معكوسة الحروف ومبلغ بصري الترتيب.
        assert_eq!(visual_to_logical("باتك"), "كتاب");
        assert_eq!(visual_to_logical("1,500,000 غلبملا"), "المبلغ 1,500,000");
        assert_eq!(visual_to_logical("2026/01/15 خيراتلا"), "التاريخ 2026/01/15");
        assert_eq!(
            visual_to_logical("ahmdze@gmail.com ديربلا"),
            "البريد ahmdze@gmail.com"
        );
        // الأرقام المشرقية تُرسم يساراً ليمين ولا تُعكس.
        assert_eq!(visual_to_logical("١٢٣٤ مقرلا"), "الرقم ١٢٣٤");
    }

    #[test]
    fn ppocr_lang_routing_covers_arabic_script_only() {
        for lang in [
            "ara", "ar", "ar-EG", "fas", "fa", "urd", "ur", "ckb", "ara+eng",
        ] {
            assert!(ppocr_supports_lang(lang), "{lang}");
        }
        for lang in ["eng", "auto", "", "fra", "rus", "kmr"] {
            assert!(!ppocr_supports_lang(lang), "{lang}");
        }
    }

    #[test]
    fn word_segments_split_on_wide_gaps() {
        let mut img = image::RgbImage::from_pixel(60, 10, image::Rgb([255, 255, 255]));
        for x in 2..12 {
            for y in 2..8 {
                img.put_pixel(x, y, image::Rgb([0, 0, 0]));
            }
        }
        for x in 40..55 {
            for y in 2..8 {
                img.put_pixel(x, y, image::Rgb([0, 0, 0]));
            }
        }
        assert_eq!(word_segments(&img), vec![(2, 12), (40, 55)]);
    }

    #[test]
    fn ctc_decode_drops_blank_and_repeats() {
        // أصناف: فراغ، ثم حرفان من القاموس مع تكرار وفراغ بينهما.
        let classes = 749;
        let mut vals = vec![0.0f32; 4 * classes];
        vals[1] = 1.0; // أول حرف قاموس
        vals[classes + 1] = 1.0; // تكرار يسقط
        vals[2 * classes] = 1.0; // فراغ
        vals[3 * classes + 1] = 1.0; // الحرف نفسه بعد فراغ يبقى
        let decoded = ctc_decode(&vals, 4, classes);
        assert_eq!(decoded.chars().count(), 2);
    }

    /// اختبار سطر/صفحة مولّدة عند توفر الحزمة محلياً، ويُتخطى بوضوح عند غيابها.
    #[cfg(feature = "ocr")]
    #[test]
    fn generated_page_recognition_when_pack_available() {
        let Some(dir) = std::env::var_os("PAPERBAT_PPOCR_MODELS").map(PathBuf::from) else {
            eprintln!("skipping: PAPERBAT_PPOCR_MODELS not set");
            return;
        };
        if !has_ppocr_arabic_pack(&dir) {
            eprintln!("skipping: Arabic PP-OCR pack not in {}", dir.display());
            return;
        }
        let Some(img_path) = std::env::var_os("PAPERBAT_PPOCR_TEST_IMAGE") else {
            eprintln!("skipping: PAPERBAT_PPOCR_TEST_IMAGE not set");
            return;
        };
        let img = image::open(&img_path).expect("open test image").to_rgb8();
        let engine = PpOcrEngine::load(&dir).expect("load pack");
        let (text, words) = engine.recognize_rgb(&img).expect("recognize page");
        println!(
            "PPOCR_TEXT_BEGIN\n{text}\nPPOCR_TEXT_END words={}",
            words.len()
        );
        assert!(!text.trim().is_empty());
        assert!(!words.is_empty());
    }
}
