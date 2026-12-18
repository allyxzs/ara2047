//! ARA 2047 AI Safety Checklist Builder — scoring core, trilingual page, HTTP handler.
//! Stdlib only, no external crates, binds only 127.0.0.1.
pub mod json;

use json::Value;
use std::collections::BTreeMap;

pub const AGENT: &str = "ara2047";
pub const PORT: u16 = 20470;
pub const VERSION: &str = "1.0.0";
pub const METRICS: [(&str, f64, bool); 4] = [("coverage", 0.3, false), ("evidence", 0.25, false), ("testing", 0.25, false), ("monitoring", 0.2, false)];
pub const DEMO: [(&str, [f64; 4]); 6] = [
    ("Data Review", [92.0, 88.0, 76.0, 64.0]),
    ("Red Team", [84.0, 79.0, 95.0, 58.0]),
    ("Access Control", [96.0, 91.0, 83.0, 87.0]),
    ("Incident Plan", [71.0, 66.0, 59.0, 73.0]),
    ("Model Card", [88.0, 94.0, 62.0, 49.0]),
    ("Rollback Drill", [77.0, 72.0, 88.0, 81.0]),
];

pub fn band_of(score: f64) -> &'static str {
    if score >= 80.0 { "excellent" } else if score >= 65.0 { "good" }
    else if score >= 50.0 { "watch" } else { "critical" }
}

fn round1(x: f64) -> f64 { (x * 10.0).round() / 10.0 }

pub fn score_item(item: &Value) -> Result<Value, String> {
    let name = item.get("name").and_then(Value::as_str).unwrap_or("");
    if name.trim().is_empty() {
        return Err("item.name is required".into());
    }
    let mut total = 0.0;
    let mut metrics = BTreeMap::new();
    let mut flags = Vec::new();
    for (key, weight, invert) in METRICS {
        let raw = item.get(key).and_then(Value::as_num)
            .ok_or_else(|| format!("metric {key} must be 0-100"))?;
        if !(0.0..=100.0).contains(&raw) {
            return Err(format!("metric {key} must be 0-100"));
        }
        metrics.insert(key.to_string(), Value::Num(raw));
        let eff = if invert { 100.0 - raw } else { raw };
        total += weight * eff;
        if eff < 40.0 {
            flags.push(Value::Str(key.to_string()));
        }
    }
    let score = round1(total);
    let mut out = BTreeMap::new();
    out.insert("name".into(), Value::Str(name.to_string()));
    out.insert("score".into(), Value::Num(score));
    out.insert("band".into(), Value::Str(band_of(score).into()));
    out.insert("level".into(), Value::Num((score / 20.0).floor().min(5.0)));
    out.insert("flags".into(), Value::Arr(flags));
    out.insert("metrics".into(), Value::Obj(metrics));
    Ok(Value::Obj(out))
}

pub fn analyze(input: &Value) -> Result<Value, String> {
    let items = match input {
        Value::Arr(items) => items.clone(),
        _ => match input.get("items") {
            Some(Value::Arr(items)) => items.clone(),
            _ => return Err("expected items array".into()),
        },
    };
    if items.is_empty() {
        return Err("expected at least one item".into());
    }
    let mut scored = Vec::new();
    for it in &items {
        scored.push(score_item(it)?);
    }
    let scores: Vec<f64> = scored.iter().filter_map(|s| s.get("score").and_then(Value::as_num)).collect();
    let average = round1(scores.iter().sum::<f64>() / scores.len() as f64);
    let mut order: Vec<usize> = (0..scored.len()).collect();
    order.sort_by(|a, b| scores[*b].partial_cmp(&scores[*a]).unwrap());
    let flagged = scored.iter().filter(|s| matches!(s.get("flags"), Some(Value::Arr(f)) if !f.is_empty())).count();
    let mut recs = Vec::new();
    if scored.iter().any(|s| s.get("band").and_then(Value::as_str) == Some("critical")) {
        recs.push(Value::Str("rec_critical".into()));
    }
    if flagged > 0 {
        recs.push(Value::Str("rec_flags".into()));
    }
    recs.push(Value::Str(if average >= 80.0 { "rec_routine" } else { "rec_improve" }.into()));
    let name_of = |i: usize| scored[i].get("name").and_then(Value::as_str).unwrap_or("").to_string();
    let mut summary = BTreeMap::new();
    summary.insert("count".into(), Value::Num(scored.len() as f64));
    summary.insert("average".into(), Value::Num(average));
    summary.insert("best".into(), Value::Str(name_of(order[0])));
    summary.insert("worst".into(), Value::Str(name_of(order[order.len() - 1])));
    summary.insert("flagged".into(), Value::Num(flagged as f64));
    let mut out = BTreeMap::new();
    out.insert("agent".into(), Value::Str(AGENT.into()));
    out.insert("items".into(), Value::Arr(scored));
    out.insert("summary".into(), Value::Obj(summary));
    out.insert("recommendations".into(), Value::Arr(recs));
    Ok(Value::Obj(out))
}

pub fn demo_input() -> Value {
    let items = DEMO.iter().map(|(name, vals)| {
        let mut m = BTreeMap::new();
        m.insert("name".into(), Value::Str(name.to_string()));
        for ((key, _, _), v) in METRICS.iter().zip(vals.iter()) {
            m.insert(key.to_string(), Value::Num(*v));
        }
        Value::Obj(m)
    }).collect();
    let mut root = BTreeMap::new();
    root.insert("items".into(), Value::Arr(items));
    Value::Obj(root)
}

pub fn demo_result() -> Value {
    analyze(&demo_input()).expect("demo is valid")
}

pub fn grafico_svg() -> String {
    let result = demo_result();
    let items = match result.get("items") { Some(Value::Arr(v)) => v.clone(), _ => Vec::new() };
    let height = 76 + items.len() * 44;
    let mut out = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"760\" height=\"{height}\" viewBox=\"0 0 760 {height}\">\n<rect width=\"760\" height=\"{height}\" fill=\"#07090f\"/>\n<text x=\"24\" y=\"34\" font-size=\"20\" font-weight=\"bold\" fill=\"#f3f6fb\">ARA 2047 · AI Safety Checklist Builder — demo scores</text>\n");
    for (i, it) in items.iter().enumerate() {
        let y = 56 + i * 44;
        let score = it.get("score").and_then(Value::as_num).unwrap_or(0.0);
        let w = (score * 4.4).round() as i64;
        let name = it.get("name").and_then(Value::as_str).unwrap_or("");
        out.push_str(&format!(
            "<text x=\"24\" y=\"{}\" font-size=\"15\" fill=\"#e5ebf5\">{name}</text><rect x=\"230\" y=\"{y}\" width=\"440\" height=\"20\" rx=\"6\" fill=\"#1c2436\"/><rect x=\"230\" y=\"{y}\" width=\"{w}\" height=\"20\" rx=\"6\" fill=\"#fbbf24\"/><text x=\"682\" y=\"{}\" font-size=\"15\" font-weight=\"bold\" fill=\"#fbbf24\">\u{7b}score:.1\u{7d}</text>\n",
            y + 16, y + 16, score = score));
    }
    out.push_str("</svg>\n");
    out
}

/// Trilingual dictionaries as JSON; en/pt/es share the exact same keys.
pub const I18N_JSON: &str = r##"{"en": {"analyze": "Score it", "analyzeHint": "Type values from 0 to 100; nothing leaves this machine.", "analyzeTitle": "Score your own item", "average": "Average score", "band_critical": "Critical", "band_excellent": "Excellent", "band_good": "Good", "band_watch": "Watch", "best": "Best", "error": "Could not score. Check the values and try again.", "fName": "Name", "flagged": "Flagged items", "flags": "Flags", "footer": "ARA 2047 · runs only on 127.0.0.1 · no account, no telemetry, no external network.", "items": "Safety gates", "level": "Level", "limits": "Honest limits: checklist scores come from your self-assessment. This builder does not audit real systems and does not replace independent safety, security or regulatory review; demo gates are fictional.", "loading": "Loading demo…", "m1": "Control coverage", "m2": "Evidence", "m3": "Testing depth", "m4": "Monitoring", "noFlags": "No flags.", "rec_critical": "Fix critical items before anything else.", "rec_flags": "Review flagged metrics below 40.", "rec_improve": "Raise the weakest metrics and re-score.", "rec_routine": "Keep routine monitoring; re-score after changes.", "result": "Result", "score": "score", "slogan": "No gate, no launch.", "subtitle": "Build a pre-deployment safety checklist for AI systems: control coverage, evidence, testing depth and monitoring decide whether each gate opens.", "summary": "Summary", "title": "AI Safety Checklist Builder", "worst": "Weakest"}, "es": {"analyze": "Puntuar", "analyzeHint": "Escribe valores de 0 a 100; nada sale de esta máquina.", "analyzeTitle": "Puntúa tu propio elemento", "average": "Puntuación media", "band_critical": "Crítico", "band_excellent": "Excelente", "band_good": "Bueno", "band_watch": "Atención", "best": "Mejor", "error": "No se pudo puntuar. Revisa los valores e inténtalo de nuevo.", "fName": "Nombre", "flagged": "Elementos marcados", "flags": "Alertas", "footer": "ARA 2047 · se ejecuta solo en 127.0.0.1 · sin cuenta, sin telemetría, sin red externa.", "items": "Puertas de seguridad", "level": "Nivel", "limits": "Límites honestos: las puntuaciones vienen de tu autoevaluación. Este constructor no audita sistemas reales y no reemplaza la revisión independiente de seguridad o regulatoria; las puertas de la demo son ficticias.", "loading": "Cargando demo…", "m1": "Cobertura de controles", "m2": "Evidencia", "m3": "Profundidad de pruebas", "m4": "Monitoreo", "noFlags": "Sin alertas.", "rec_critical": "Corrige los elementos críticos antes que nada.", "rec_flags": "Revisa las métricas marcadas por debajo de 40.", "rec_improve": "Sube las métricas más débiles y vuelve a puntuar.", "rec_routine": "Mantén el monitoreo de rutina; vuelve a puntuar tras cambios.", "result": "Resultado", "score": "puntos", "slogan": "Sin puerta, no hay lanzamiento.", "subtitle": "Crea una lista de seguridad previa al despliegue para sistemas de IA: cobertura de controles, evidencia, profundidad de pruebas y monitoreo deciden si cada puerta se abre.", "summary": "Resumen", "title": "Constructor de Checklist de Seguridad de IA", "worst": "Más débil"}, "pt": {"analyze": "Pontuar", "analyzeHint": "Digite valores de 0 a 100; nada sai desta máquina.", "analyzeTitle": "Pontue seu próprio item", "average": "Pontuação média", "band_critical": "Crítico", "band_excellent": "Excelente", "band_good": "Bom", "band_watch": "Atenção", "best": "Melhor", "error": "Não foi possível pontuar. Confira os valores e tente de novo.", "fName": "Nome", "flagged": "Itens sinalizados", "flags": "Alertas", "footer": "ARA 2047 · roda só em 127.0.0.1 · sem conta, sem telemetria, sem rede externa.", "items": "Portões de segurança", "level": "Nível", "limits": "Limites honestos: as pontuações vêm da sua autoavaliação. Este construtor não audita sistemas reais e não substitui revisão independente de segurança ou regulatória; os portões da demo são fictícios.", "loading": "Carregando demo…", "m1": "Cobertura de controles", "m2": "Evidências", "m3": "Profundidade de testes", "m4": "Monitoramento", "noFlags": "Sem alertas.", "rec_critical": "Corrija os itens críticos antes de qualquer outra coisa.", "rec_flags": "Revise as métricas sinalizadas abaixo de 40.", "rec_improve": "Eleve as métricas mais fracas e pontue de novo.", "rec_routine": "Mantenha o monitoramento de rotina; pontue de novo após mudanças.", "result": "Resultado", "score": "pontos", "slogan": "Sem portão, sem lançamento.", "subtitle": "Monte um checklist de segurança pré-implantação para sistemas de IA: cobertura de controles, evidências, profundidade de testes e monitoramento decidem se cada portão abre.", "summary": "Resumo", "title": "Construtor de Checklist de Segurança de IA", "worst": "Mais fraco"}}"##;

pub fn pagina_html() -> &'static str {
    r##"<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>ARA 2047 · AI Safety Checklist Builder</title>
<style>
:root{--accent:#fbbf24;--bg:#07090f;--panel:rgba(255,255,255,.055);--line:rgba(255,255,255,.13);--text:#f3f6fb;--muted:#9aa7ba}
*{box-sizing:border-box}body{margin:0;font-family:system-ui,-apple-system,'Segoe UI',sans-serif;background:radial-gradient(900px 500px at 85% -10%,color-mix(in srgb,var(--accent) 22%,transparent),transparent),var(--bg);color:var(--text)}
.wrap{max-width:1180px;margin:0 auto;padding:26px 20px 44px}
header{display:flex;flex-wrap:wrap;gap:16px;align-items:flex-start;justify-content:space-between}
.badge{display:inline-block;padding:5px 12px;border:1px solid var(--accent);color:var(--accent);border-radius:999px;font-size:12px;font-weight:700;letter-spacing:.12em}
h1{font-size:clamp(28px,4.6vw,46px);margin:12px 0 6px;line-height:1.08}
.slogan{color:var(--accent);font-weight:700;margin:0 0 8px}.sub{color:var(--muted);max-width:680px;line-height:1.55;margin:0}
.langs{display:flex;gap:6px;background:var(--panel);border:1px solid var(--line);border-radius:999px;padding:5px}
.langs button{border:0;background:transparent;color:var(--muted);padding:7px 14px;border-radius:999px;cursor:pointer;font-weight:700}
.langs button.on{background:var(--accent);color:#0a0d14}
.grid{display:grid;gap:18px;margin-top:24px}
.layout-wide .grid{grid-template-columns:1fr}
.layout-split .grid{grid-template-columns:minmax(280px,5fr) 7fr}
.layout-rail .grid{grid-template-columns:minmax(250px,4fr) 8fr}
.layout-center .grid{grid-template-columns:1fr}
.card{background:var(--panel);border:1px solid var(--line);border-radius:22px;padding:20px;backdrop-filter:blur(10px)}
.layout-center .hero-card{max-width:560px;margin:0 auto;width:100%;text-align:center}
h2{margin:0 0 14px;font-size:19px}
.pills{display:flex;flex-wrap:wrap;gap:10px}
.pill{border:1px solid var(--line);border-radius:16px;padding:10px 14px;min-width:130px;flex:1}
.pill b{display:block;font-size:26px;color:var(--accent)}.pill span{color:var(--muted);font-size:13px}
.items{display:grid;grid-template-columns:repeat(auto-fit,minmax(240px,1fr));gap:14px}
.item{border:1px solid var(--line);border-radius:18px;padding:16px;background:rgba(0,0,0,.22)}
.item h3{margin:0 0 4px;font-size:16px}.big{font-size:40px;font-weight:800;color:var(--accent);line-height:1}
.band{display:inline-block;padding:3px 10px;border-radius:999px;border:1px solid var(--accent);color:var(--accent);font-size:12px;font-weight:700;margin-left:8px;vertical-align:middle}
.bar{height:7px;background:rgba(255,255,255,.1);border-radius:4px;margin:4px 0 10px}.bar i{display:block;height:100%;background:var(--accent);border-radius:4px}
.mrow{display:flex;justify-content:space-between;font-size:13px;color:var(--muted)}
.flags{color:#fca5a5;font-size:13px;min-height:18px}
form{display:grid;grid-template-columns:repeat(auto-fit,minmax(150px,1fr));gap:12px}
label{font-size:13px;color:var(--muted);display:flex;flex-direction:column;gap:6px}
input{background:rgba(0,0,0,.35);border:1px solid var(--line);border-radius:12px;color:var(--text);padding:11px;font-size:15px;width:100%}
button.go{background:var(--accent);color:#0a0d14;border:0;border-radius:999px;padding:12px 22px;font-weight:800;cursor:pointer;align-self:end}
.recs li{margin:6px 0;color:var(--muted)}.limits{color:var(--muted);line-height:1.55;font-size:14px}
footer{color:var(--muted);font-size:13px;margin-top:22px;text-align:center}
@media(max-width:760px){.layout-split .grid,.layout-rail .grid{grid-template-columns:1fr}}
.checklist{display:flex;flex-direction:column;gap:14px;justify-content:center;height:210px}.check{height:34px;border:2px solid var(--accent);border-radius:12px;position:relative;background:color-mix(in srgb,var(--accent) 10%,transparent)}.check.on::after{content:'✓';position:absolute;left:14px;top:2px;color:var(--accent);font-size:22px;font-weight:800}.check::before{content:'';position:absolute;left:52px;top:13px;width:55%;height:7px;border-radius:4px;background:var(--muted);opacity:.55}
</style>
</head>
<body class="layout-rail">
<div class="wrap">
<header>
<div><span class="badge">ARA 2047 · 127.0.0.1:20470</span>
<h1 data-i18n="title"></h1><p class="slogan" data-i18n="slogan"></p><p class="sub" data-i18n="subtitle"></p></div>
<nav class="langs" aria-label="Language">
<button data-lang="en">EN</button><button data-lang="pt">PT</button><button data-lang="es">ES</button>
</nav>
</header>
<div class="grid">
<section class="card hero-card"><div class="hero checklist"><span class="check on"></span><span class="check on"></span><span class="check"></span><span class="check on"></span></div><div class="pills" id="summary" style="margin-top:14px"></div></section>
<section class="card"><h2 data-i18n="items"></h2><div class="items" id="items"><p data-i18n="loading"></p></div>
<h2 data-i18n="summary" style="margin-top:20px"></h2><ul class="recs" id="recs"></ul></section>
</div>
<section class="card" style="margin-top:18px"><h2 data-i18n="analyzeTitle"></h2>
<p class="sub" data-i18n="analyzeHint" style="margin-bottom:14px"></p>
<form id="form">
<label><span data-i18n="fName"></span><input name="name" required value="My item"></label>
<label><span data-i18n="m1"></span><input name="coverage" type="number" min="0" max="100" value="70" required></label>
<label><span data-i18n="m2"></span><input name="evidence" type="number" min="0" max="100" value="65" required></label>
<label><span data-i18n="m3"></span><input name="testing" type="number" min="0" max="100" value="80" required></label>
<label><span data-i18n="m4"></span><input name="monitoring" type="number" min="0" max="100" value="55" required></label>
<button class="go" type="submit" data-i18n="analyze"></button>
</form>
<p id="result" aria-live="polite"></p></section>
<p class="limits card" style="margin-top:18px" data-i18n="limits"></p>
<footer data-i18n="footer"></footer>
</div>
<script>
const I18N = {"en": {"analyze": "Score it", "analyzeHint": "Type values from 0 to 100; nothing leaves this machine.", "analyzeTitle": "Score your own item", "average": "Average score", "band_critical": "Critical", "band_excellent": "Excellent", "band_good": "Good", "band_watch": "Watch", "best": "Best", "error": "Could not score. Check the values and try again.", "fName": "Name", "flagged": "Flagged items", "flags": "Flags", "footer": "ARA 2047 · runs only on 127.0.0.1 · no account, no telemetry, no external network.", "items": "Safety gates", "level": "Level", "limits": "Honest limits: checklist scores come from your self-assessment. This builder does not audit real systems and does not replace independent safety, security or regulatory review; demo gates are fictional.", "loading": "Loading demo…", "m1": "Control coverage", "m2": "Evidence", "m3": "Testing depth", "m4": "Monitoring", "noFlags": "No flags.", "rec_critical": "Fix critical items before anything else.", "rec_flags": "Review flagged metrics below 40.", "rec_improve": "Raise the weakest metrics and re-score.", "rec_routine": "Keep routine monitoring; re-score after changes.", "result": "Result", "score": "score", "slogan": "No gate, no launch.", "subtitle": "Build a pre-deployment safety checklist for AI systems: control coverage, evidence, testing depth and monitoring decide whether each gate opens.", "summary": "Summary", "title": "AI Safety Checklist Builder", "worst": "Weakest"}, "es": {"analyze": "Puntuar", "analyzeHint": "Escribe valores de 0 a 100; nada sale de esta máquina.", "analyzeTitle": "Puntúa tu propio elemento", "average": "Puntuación media", "band_critical": "Crítico", "band_excellent": "Excelente", "band_good": "Bueno", "band_watch": "Atención", "best": "Mejor", "error": "No se pudo puntuar. Revisa los valores e inténtalo de nuevo.", "fName": "Nombre", "flagged": "Elementos marcados", "flags": "Alertas", "footer": "ARA 2047 · se ejecuta solo en 127.0.0.1 · sin cuenta, sin telemetría, sin red externa.", "items": "Puertas de seguridad", "level": "Nivel", "limits": "Límites honestos: las puntuaciones vienen de tu autoevaluación. Este constructor no audita sistemas reales y no reemplaza la revisión independiente de seguridad o regulatoria; las puertas de la demo son ficticias.", "loading": "Cargando demo…", "m1": "Cobertura de controles", "m2": "Evidencia", "m3": "Profundidad de pruebas", "m4": "Monitoreo", "noFlags": "Sin alertas.", "rec_critical": "Corrige los elementos críticos antes que nada.", "rec_flags": "Revisa las métricas marcadas por debajo de 40.", "rec_improve": "Sube las métricas más débiles y vuelve a puntuar.", "rec_routine": "Mantén el monitoreo de rutina; vuelve a puntuar tras cambios.", "result": "Resultado", "score": "puntos", "slogan": "Sin puerta, no hay lanzamiento.", "subtitle": "Crea una lista de seguridad previa al despliegue para sistemas de IA: cobertura de controles, evidencia, profundidad de pruebas y monitoreo deciden si cada puerta se abre.", "summary": "Resumen", "title": "Constructor de Checklist de Seguridad de IA", "worst": "Más débil"}, "pt": {"analyze": "Pontuar", "analyzeHint": "Digite valores de 0 a 100; nada sai desta máquina.", "analyzeTitle": "Pontue seu próprio item", "average": "Pontuação média", "band_critical": "Crítico", "band_excellent": "Excelente", "band_good": "Bom", "band_watch": "Atenção", "best": "Melhor", "error": "Não foi possível pontuar. Confira os valores e tente de novo.", "fName": "Nome", "flagged": "Itens sinalizados", "flags": "Alertas", "footer": "ARA 2047 · roda só em 127.0.0.1 · sem conta, sem telemetria, sem rede externa.", "items": "Portões de segurança", "level": "Nível", "limits": "Limites honestos: as pontuações vêm da sua autoavaliação. Este construtor não audita sistemas reais e não substitui revisão independente de segurança ou regulatória; os portões da demo são fictícios.", "loading": "Carregando demo…", "m1": "Cobertura de controles", "m2": "Evidências", "m3": "Profundidade de testes", "m4": "Monitoramento", "noFlags": "Sem alertas.", "rec_critical": "Corrija os itens críticos antes de qualquer outra coisa.", "rec_flags": "Revise as métricas sinalizadas abaixo de 40.", "rec_improve": "Eleve as métricas mais fracas e pontue de novo.", "rec_routine": "Mantenha o monitoramento de rotina; pontue de novo após mudanças.", "result": "Resultado", "score": "pontos", "slogan": "Sem portão, sem lançamento.", "subtitle": "Monte um checklist de segurança pré-implantação para sistemas de IA: cobertura de controles, evidências, profundidade de testes e monitoramento decidem se cada portão abre.", "summary": "Resumo", "title": "Construtor de Checklist de Segurança de IA", "worst": "Mais fraco"}};
const KEYS = ["coverage", "evidence", "testing", "monitoring"];
const SHOW_LEVEL = false;
let lang = localStorage.getItem('ara2047-lang') || 'en';
if (!I18N[lang]) lang = 'en';
let data = null;
const t = k => (I18N[lang] && I18N[lang][k]) || I18N.en[k] || k;
const esc = s => String(s).replace(/[&<>"']/g, c => ({'&':'&amp;','<':'&lt;','>':'&gt;','"':'&quot;',"'":'&#39;'}[c]));
function render() {
  document.documentElement.lang = lang === 'pt' ? 'pt-BR' : lang;
  document.querySelectorAll('[data-i18n]').forEach(el => el.textContent = t(el.dataset.i18n));
  document.querySelectorAll('[data-lang]').forEach(b => b.classList.toggle('on', b.dataset.lang === lang));
  if (!data) return;
  const s = data.summary;
  document.getElementById('summary').innerHTML =
    `<div class="pill"><b>${s.average}</b><span>${t('average')}</span></div>` +
    `<div class="pill"><b>${esc(s.best)}</b><span>${t('best')}</span></div>` +
    `<div class="pill"><b>${s.flagged}</b><span>${t('flagged')}</span></div>`;
  document.getElementById('items').innerHTML = data.items.map(it => `
    <article class="item"><h3>${esc(it.name)}</h3>
    <div><span class="big">${it.score}</span><span class="band">${t('band_' + it.band)}</span></div>
    ${SHOW_LEVEL ? `<p class="mrow"><span>${t('level')}</span><b>${it.level} / 5</b></p>` : ''}
    ${KEYS.map((k, i) => `<div class="mrow"><span>${t('m' + (i + 1))}</span><span>${it.metrics[k]}</span></div><div class="bar"><i style="width:${it.metrics[k]}%"></i></div>`).join('')}
    <p class="flags">${it.flags.length ? t('flags') + ': ' + it.flags.map(f => t('m' + (KEYS.indexOf(f) + 1))).join(', ') : t('noFlags')}</p>
    </article>`).join('');
  document.getElementById('recs').innerHTML = data.recommendations.map(r => `<li>${t(r)}</li>`).join('');
}
document.querySelectorAll('[data-lang]').forEach(b => b.addEventListener('click', () => {
  lang = b.dataset.lang; localStorage.setItem('ara2047-lang', lang); render();
}));
fetch('/api/demo').then(r => r.json()).then(d => { data = d; render(); }).catch(() => render());
document.getElementById('form').addEventListener('submit', async ev => {
  ev.preventDefault();
  const fd = new FormData(ev.target);
  const item = { name: fd.get('name') };
  KEYS.forEach(k => item[k] = Number(fd.get(k)));
  const out = document.getElementById('result');
  try {
    const r = await fetch('/api/check', { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify({ items: [item] }) });
    if (!r.ok) throw new Error('bad');
    const d = await r.json(); const it = d.items[0];
    out.textContent = `${t('result')}: ${it.name} — ${it.score} ${t('score')} · ${t('band_' + it.band)}`;
  } catch (e) { out.textContent = t('error'); }
});
render();
</script>
</body>
</html>
"##
}

/// Pure HTTP handler: (method, path, body) -> (status, content type, body).
pub fn handle(method: &str, path: &str, body: &str) -> (u16, &'static str, String) {
    match (method, path) {
        ("GET", "/") => (200, "text/html; charset=utf-8", pagina_html().to_string()),
        ("GET", "/api/health") => (200, "application/json; charset=utf-8",
            format!("{{\"ok\":true,\"agente\":\"{AGENT}\",\"porta\":{PORT}}}")),
        ("GET", "/api/demo") => (200, "application/json; charset=utf-8", demo_result().to_json()),
        ("POST", "/api/check") => match json::parse(body).and_then(|v| analyze(&v)) {
            Ok(result) => (200, "application/json; charset=utf-8", result.to_json()),
            Err(e) => (400, "application/json; charset=utf-8",
                format!("{{\"ok\":false,\"error\":{}}}", json::quote(&e))),
        },
        _ => (404, "application/json; charset=utf-8",
            "{\"ok\":false,\"error\":\"not found\"}".to_string()),
    }
}
