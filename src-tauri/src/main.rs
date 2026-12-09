#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use base64::Engine;
use rusqlite::{params, Connection};
use serde::Serialize;
use std::fs;
use std::path::PathBuf;
use std::sync::Mutex;
use tauri::{Emitter, Manager, State};

struct Db(Mutex<Connection>);

#[derive(Serialize)]
struct Poet { id: i64, name: String, npoems: i64 }
#[derive(Serialize)]
struct Book { id: i64, name: String, npoems: i64 }
#[derive(Serialize)]
struct PoemItem { id: i64, num: i64, title: String }
#[derive(Serialize)]
struct Poem { id: i64, title: String, about: String, body: String, poet: String, poet_id: i64, book: String, book_id: i64 }
#[derive(Serialize)]
struct Hit { id: i64, title: String, poet: String, snippet: String }

fn norm(s: &str) -> String {
    let mut o = String::with_capacity(s.len());
    for c in s.chars() {
        let c = match c {
            '\u{064B}'..='\u{0652}' | '\u{0640}' | '\u{200c}' | '\u{200d}' => continue,
            'ي' | 'ى' | 'ێ' => 'ی',
            'ك' => 'ک',
            'ه' | 'ھ' | 'ة' | 'ۀ' => 'ە',
            'ؤ' | 'ۆ' => 'و',
            x => x,
        };
        for l in c.to_lowercase() { o.push(l); }
    }
    o
}

#[tauri::command]
fn poets(db: State<Db>) -> Result<Vec<Poet>, String> {
    let c = db.0.lock().unwrap();
    let mut st = c.prepare("SELECT id,name,npoems FROM poets ORDER BY npoems DESC, name").map_err(|e| e.to_string())?;
    let rows = st.query_map([], |r| Ok(Poet { id: r.get(0)?, name: r.get(1)?, npoems: r.get(2)? })).map_err(|e| e.to_string())?;
    Ok(rows.filter_map(|x| x.ok()).collect())
}

#[tauri::command]
fn books(db: State<Db>, poet_id: i64) -> Result<Vec<Book>, String> {
    let c = db.0.lock().unwrap();
    let mut st = c.prepare("SELECT id,name,npoems FROM books WHERE poet_id=?1 ORDER BY id").map_err(|e| e.to_string())?;
    let rows = st.query_map(params![poet_id], |r| Ok(Book { id: r.get(0)?, name: r.get(1)?, npoems: r.get(2)? })).map_err(|e| e.to_string())?;
    Ok(rows.filter_map(|x| x.ok()).collect())
}

#[tauri::command]
fn poems(db: State<Db>, book_id: i64) -> Result<Vec<PoemItem>, String> {
    let c = db.0.lock().unwrap();
    let mut st = c.prepare("SELECT id,num,title FROM poems WHERE book_id=?1 ORDER BY num,id").map_err(|e| e.to_string())?;
    let rows = st.query_map(params![book_id], |r| Ok(PoemItem { id: r.get(0)?, num: r.get(1)?, title: r.get(2)? })).map_err(|e| e.to_string())?;
    Ok(rows.filter_map(|x| x.ok()).collect())
}

#[tauri::command]
fn poem(db: State<Db>, id: i64) -> Result<Poem, String> {
    let c = db.0.lock().unwrap();
    c.query_row(
        "SELECT p.id,p.title,p.about,p.body,t.name,t.id,b.name,b.id FROM poems p JOIN poets t ON t.id=p.poet_id JOIN books b ON b.id=p.book_id WHERE p.id=?1",
        params![id],
        |r| Ok(Poem { id: r.get(0)?, title: r.get(1)?, about: r.get(2)?, body: r.get(3)?, poet: r.get(4)?, poet_id: r.get(5)?, book: r.get(6)?, book_id: r.get(7)? }),
    ).map_err(|e| e.to_string())
}

#[tauri::command]
fn search(db: State<Db>, q: String) -> Result<Vec<Hit>, String> {
    let nq = norm(q.trim());
    if nq.chars().count() < 2 { return Ok(vec![]); }
    let like = format!("%{}%", nq.replace('%', "").replace('_', ""));
    let c = db.0.lock().unwrap();
    let mut st = c.prepare("SELECT p.id,p.title,t.name,p.s FROM poems p JOIN poets t ON t.id=p.poet_id WHERE p.s LIKE ?1 LIMIT 60").map_err(|e| e.to_string())?;
    let rows = st.query_map(params![like], |r| {
        let s: String = r.get(3)?;
        Ok(Hit { id: r.get(0)?, title: r.get(1)?, poet: r.get(2)?, snippet: s })
    }).map_err(|e| e.to_string())?;
    let mut out = vec![];
    for h in rows.filter_map(|x| x.ok()) {
        // build a short snippet around the match from the normalised text
        let chars: Vec<char> = h.snippet.chars().collect();
        let nqc: Vec<char> = nq.chars().collect();
        let mut pos = 0usize;
        'o: for i in 0..chars.len().saturating_sub(nqc.len() - 1) {
            if chars[i..i + nqc.len()] == nqc[..] { pos = i; break 'o; }
        }
        let a = pos.saturating_sub(30);
        let b = (pos + nqc.len() + 40).min(chars.len());
        let sn: String = chars[a..b].iter().collect::<String>().replace('\n', " ");
        out.push(Hit { id: h.id, title: h.title, poet: h.poet, snippet: sn });
    }
    Ok(out)
}

// ---------- portraits (downloaded from allekok.ir on demand, cached) ----------

fn img_dir(app: &tauri::AppHandle) -> PathBuf {
    let d = app.path().app_data_dir().unwrap_or_else(|_| PathBuf::from("."));
    let d = d.join("portraits");
    let _ = fs::create_dir_all(&d);
    d
}

fn cfg_path(app: &tauri::AppHandle) -> PathBuf {
    app.path().app_data_dir().unwrap_or_else(|_| PathBuf::from(".")).join("images.json")
}

fn default_cfg() -> serde_json::Value {
    serde_json::json!({
        "cfg_version": 2,
        "site": "https://allekok.ir",
        "list_urls": [
            "https://allekok.ir/dev/tools/poet.php?poet=all",
            "https://allekok.ir/dev/tools/poet.php"
        ],
        "per_poet_url": "https://allekok.ir/dev/tools/poet.php?poet={n}",
        "per_poet_max": 400,
        "image_urls": [
            "https://allekok.ir/style/img/poets/profile/profile_{id}.jpg",
            "https://allekok.ir/style/img/poets/profile/profile_{id}.png",
            "https://allekok.ir/style/img/poets/profile/profile_{id}.webp",
            "https://allekok.ir/style/img/poets/{id}.jpg",
            "https://allekok.ir/style/img/poets/{id}.png",
            "https://allekok.ir/style/img/poets/{id}.webp",
            "https://allekok.ir/style/img/poets/{profname}.jpg",
            "https://allekok.ir/style/img/poets/{profname}.png",
            "https://allekok.ir/style/img/poet/{id}.jpg",
            "https://allekok.ir/style/img/profile/{id}.jpg",
            "https://allekok.ir/img/poets/{id}.jpg",
            "https://allekok.ir/style/img/poets/{id}-thumb.jpg"
        ]
    })
}

fn load_cfg(app: &tauri::AppHandle) -> serde_json::Value {
    let p = cfg_path(app);
    if let Ok(s) = fs::read_to_string(&p) {
        if let Ok(v) = serde_json::from_str::<serde_json::Value>(&s) {
            // older config files (without cfg_version 2) are replaced by the new defaults
            if v.get("cfg_version").and_then(|x| x.as_u64()).unwrap_or(0) >= 2 { return v; }
        }
    }
    let v = default_cfg();
    if let Some(parent) = p.parent() { let _ = fs::create_dir_all(parent); }
    let _ = fs::write(&p, serde_json::to_string_pretty(&v).unwrap());
    v
}

fn safe_name(n: &str) -> String {
    n.chars().map(|c| if c.is_alphanumeric() { c } else { '_' }).collect()
}

#[tauri::command]
fn portrait(app: tauri::AppHandle, name: String) -> Option<String> {
    let f = img_dir(&app).join(format!("{}.img", safe_name(&name)));
    let bytes = fs::read(f).ok()?;
    let mime = if bytes.starts_with(&[0x89, b'P', b'N', b'G']) { "image/png" } else if bytes.starts_with(b"RIFF") { "image/webp" } else { "image/jpeg" };
    Some(format!("data:{};base64,{}", mime, base64::engine::general_purpose::STANDARD.encode(bytes)))
}

const UA: &str = "Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/124.0 Safari/537.36";

fn http_get(url: &str) -> Result<Vec<u8>, String> {
    let resp = ureq::get(url)
        .set("User-Agent", UA)
        .set("Accept", "image/avif,image/webp,image/*,application/json,text/html,*/*;q=0.8")
        .set("Referer", "https://allekok.ir/")
        .timeout(std::time::Duration::from_secs(25))
        .call()
        .map_err(|e| e.to_string())?;
    let mut buf = Vec::new();
    use std::io::Read;
    resp.into_reader().take(8_000_000).read_to_end(&mut buf).map_err(|e| e.to_string())?;
    Ok(buf)
}

fn looks_like_image(b: &[u8]) -> bool {
    b.starts_with(&[0xFF, 0xD8]) || b.starts_with(&[0x89, b'P', b'N', b'G']) || (b.starts_with(b"RIFF") && b.len() > 12 && &b[8..12] == b"WEBP")
}

fn abs_url(site: &str, s: &str) -> String {
    if s.starts_with("http") { s.to_string() }
    else if s.starts_with("//") { format!("https:{}", s) }
    else if s.starts_with('/') { format!("{}{}", site, s) }
    else { format!("{}/{}", site, s) }
}

/// Walk the JSON from allekok and collect (id, profname, image-ish string fields) per poet.
fn collect_poets(v: &serde_json::Value, out: &mut Vec<(String, String, Vec<String>)>) {
    match v {
        serde_json::Value::Array(a) => for x in a { collect_poets(x, out); },
        serde_json::Value::Object(m) => {
            if let Some(pn) = m.get("profname").and_then(|x| x.as_str()) {
                let id = m.get("id").map(|x| x.to_string().trim_matches('"').to_string()).unwrap_or_default();
                let mut imgs = vec![];
                for (k, val) in m {
                    if let Some(s) = val.as_str() {
                        let kl = k.to_lowercase();
                        let sl = s.to_lowercase();
                        let extish = sl.ends_with(".jpg") || sl.ends_with(".jpeg") || sl.ends_with(".png") || sl.ends_with(".webp") || sl.contains(".jpg?") || sl.contains(".png?");
                        if extish || ((kl.contains("img") || kl.contains("image") || kl.contains("pic") || kl.contains("photo") || kl.contains("avatar")) && !s.is_empty()) {
                            imgs.push(s.to_string());
                        }
                    }
                }
                out.push((id, pn.to_string(), imgs));
            } else {
                for (_, x) in m { collect_poets(x, out); }
            }
        }
        _ => {}
    }
}

/// every src="..." / data-src / url(...) that looks like an image inside a piece of HTML
fn scrape_imgs(html: &str) -> Vec<String> {
    let mut out = vec![];
    for key in ["src=\"", "src='", "data-src=\"", "url(", "url('", "url(\""] {
        let mut rest = html;
        while let Some(i) = rest.find(key) {
            rest = &rest[i + key.len()..];
            let end = rest.find(|c| c == '"' || c == '\'' || c == ')' || c == ' ').unwrap_or(rest.len());
            let u = &rest[..end];
            let l = u.to_lowercase();
            if l.contains(".jpg") || l.contains(".jpeg") || l.contains(".png") || l.contains(".webp") { out.push(u.to_string()); }
            rest = &rest[end.min(rest.len())..];
        }
    }
    out
}

#[tauri::command]
fn fetch_portraits(app: tauri::AppHandle, db: State<Db>) -> Result<(), String> {
    let names: Vec<String> = {
        let c = db.0.lock().unwrap();
        let mut st = c.prepare("SELECT name FROM poets").map_err(|e| e.to_string())?;
        let rows = st.query_map([], |r| r.get::<_, String>(0)).map_err(|e| e.to_string())?;
        rows.filter_map(|x| x.ok()).collect()
    };
    let cfg = load_cfg(&app);
    let dir = img_dir(&app);
    let log_path = app.path().app_data_dir().unwrap_or_else(|_| PathBuf::from(".")).join("portraits.log");
    std::thread::spawn(move || {
        let mut log = String::new();
        let site = cfg["site"].as_str().unwrap_or("https://allekok.ir").to_string();
        let strs = |k: &str| -> Vec<String> { cfg[k].as_array().map(|a| a.iter().filter_map(|x| x.as_str().map(String::from)).collect()).unwrap_or_default() };
        let list_urls = strs("list_urls");
        let patterns = strs("image_urls");
        let mut info: Vec<(String, String, Vec<String>)> = vec![];
        let mut list_err = String::new();

        // 1) the full poet list
        for u in &list_urls {
            match http_get(u) {
                Ok(b) => {
                    log.push_str(&format!("LIST {} -> {} bytes: {}\n", u, b.len(), String::from_utf8_lossy(&b[..b.len().min(300)])));
                    if let Ok(v) = serde_json::from_slice::<serde_json::Value>(&b) { collect_poets(&v, &mut info); }
                    if !info.is_empty() { break; }
                }
                Err(e) => { log.push_str(&format!("LIST {} -> ERROR {}\n", u, e)); list_err = e; }
            }
        }
        // 2) fallback: one request per poet number
        if info.is_empty() {
            if let Some(tpl) = cfg["per_poet_url"].as_str() {
                let max = cfg["per_poet_max"].as_u64().unwrap_or(400);
                let mut miss = 0;
                for n in 1..=max {
                    let u = tpl.replace("{n}", &n.to_string());
                    match http_get(&u).ok().and_then(|b| serde_json::from_slice::<serde_json::Value>(&b).ok()) {
                        Some(v) => { let before = info.len(); collect_poets(&v, &mut info); if info.len() > before { miss = 0; } else { miss += 1; } }
                        None => { miss += 1; }
                    }
                    if n <= 3 { log.push_str(&format!("PER {} -> total {}\n", u, info.len())); }
                    if miss > 40 { break; }
                }
            }
        }
        log.push_str(&format!("poets found in json: {}\n", info.len()));

        // 3) images that appear on the site itself
        let mut site_imgs: Vec<String> = vec![];
        if let Ok(b) = http_get(&site) {
            let html = String::from_utf8_lossy(&b).to_string();
            site_imgs = scrape_imgs(&html).iter().map(|s| abs_url(&site, s)).collect();
            log.push_str(&format!("home page: {} bytes, {} image urls\n", b.len(), site_imgs.len()));
        }

        let total = names.len();
        let (mut done, mut ok) = (0usize, 0usize);
        for name in &names {
            let target = dir.join(format!("{}.img", safe_name(name)));
            let mut got = target.exists();
            if !got {
                let mut urls: Vec<String> = vec![];
                if let Some((id, pn, imgs)) = info.iter().find(|(_, pn, _)| pn == name) {
                    for s in imgs { urls.push(abs_url(&site, s)); }
                    let enc: String = pn.bytes().map(|c| if c.is_ascii_alphanumeric() || c == b'-' || c == b'_' || c == b'.' { (c as char).to_string() } else { format!("%{:02X}", c) }).collect();
                    for p in &patterns { urls.push(p.replace("{id}", id).replace("{profname}", &enc)); }
                    for u in &site_imgs { if (!id.is_empty() && u.contains(&format!("/{}.", id))) || u.contains(&enc) { urls.push(u.clone()); } }
                }
                for u in urls {
                    match http_get(&u) {
                        Ok(b) if looks_like_image(&b) => { let _ = fs::write(&target, b); got = true; log.push_str(&format!("OK {} <- {}\n", name, u)); break; }
                        Ok(b) => { if done < 3 { log.push_str(&format!("NOT-IMG {} ({} bytes)\n", u, b.len())); } }
                        Err(e) => { if done < 3 { log.push_str(&format!("FAIL {} {}\n", u, e)); } }
                    }
                }
            }
            done += 1;
            if got { ok += 1; }
            let _ = app.emit("portrait-progress", serde_json::json!({ "done": done, "total": total, "ok": ok, "name": name, "got": got }));
        }
        let _ = fs::write(&log_path, &log);
        let _ = app.emit("portrait-done", serde_json::json!({ "ok": ok, "total": total, "error": list_err, "found": info.len(), "log": log_path.display().to_string() }));
    });
    Ok(())
}

fn main() {
    tauri::Builder::default()
        .setup(|app| {
            // poems.db is bundled as a resource; open read-only.
            let res = app.path().resource_dir().map_err(|e| e.to_string())?;
            let mut p = res.join("resources").join("poems.db");
            if !p.exists() { p = res.join("poems.db"); }
            let conn = Connection::open_with_flags(&p, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY)
                .map_err(|e| format!("cannot open {}: {}", p.display(), e))?;
            app.manage(Db(Mutex::new(conn)));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![poets, books, poems, poem, search, portrait, fetch_portraits])
        .run(tauri::generate_context!())
        .expect("error while running app");
}
