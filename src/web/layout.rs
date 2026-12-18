use crate::web::escape::escape_html;

/// Elementos de navegación de la web local. El orden es el de la barra.
pub const NAV_ITEMS: [(&str, &str, &str); 4] = [
    ("/", "Radar", "radar"),
    ("/historial", "Historial", "historial"),
    ("/resumen", "Resumen PR", "resumen"),
    ("/explicar", "Explicación IA", "explicar"),
];

/// Paleta y tipografía fijadas por el usuario en ADR 0006, extendidas con
/// estilos de formulario, navegación y resultados. Sin URLs ni @import.
const STYLE: &str = r#"
:root{
  --bg:#020617;--card:#0E1223;--card2:#111830;--card3:#161E3A;
  --line:#334155;--line2:#1E293B;--line3:#253048;
  --text:#F8FAFC;--text2:#E2E8F0;--muted:#94A3B8;--muted2:#64748B;
  --accent:#22C55E;--accent2:#16A34A;--accent3:#052e16;
  --warn:#F59E0B;--warn2:#78350F;--danger:#F87171;--danger2:#7F1D1D;
  --info:#38BDF8;--info2:#0C4A6E;
  --focus:#22C55E;
  --shadow-sm:0 1px 2px rgba(0,0,0,.3);
  --shadow:0 4px 12px rgba(0,0,0,.4),0 2px 4px rgba(0,0,0,.3);
  --shadow-lg:0 12px 28px rgba(0,0,0,.5),0 4px 8px rgba(0,0,0,.3);
  --radius:.6rem;--radius-sm:.4rem;--radius-lg:.8rem;
  --transition:150ms cubic-bezier(.2,.8,.2,1);
}
*,*::before,*::after{box-sizing:border-box}
html{scroll-behavior:smooth}
@media (prefers-reduced-motion:reduce){html{scroll-behavior:auto}*{transition:none!important;animation:none!important}}
body{
  margin:0;padding:0 1.25rem 3rem;
  background:
    radial-gradient(ellipse 80% 50% at 50% -10%,rgba(11,27,43,.8) 0,transparent 60%),
    radial-gradient(circle at 50% 120%,rgba(22,30,58,.4) 0,transparent 50%),
    var(--bg);
  color:var(--text);
  font-family:"IBM Plex Sans","JetBrains Mono",ui-sans-serif,system-ui,SFMono-Regular,Consolas,monospace;
  line-height:1.7;min-height:100vh;
  -webkit-font-smoothing:antialiased;-moz-osx-font-smoothing:grayscale;
}
main{max-width:80rem;margin:0 auto;padding-top:.5rem}
a{color:var(--info);text-decoration:none;transition:color var(--transition)}
a:hover{color:var(--accent)}
h1{
  color:var(--accent);font-size:clamp(2rem,5vw,3rem);margin:0 0 .25rem;
  line-height:1.15;letter-spacing:-.02em;font-weight:700;
}
.repo-name{color:var(--text);font-weight:400;word-break:break-word}
h2{color:var(--accent);font-size:.75rem;text-transform:uppercase;letter-spacing:.14em;margin:0 0 .85rem;font-weight:600}
h3{color:var(--muted);font-size:.8rem;font-weight:500;margin:1.1rem 0 .4rem}
p{margin:.4rem 0;color:var(--text2)}
.nav{
  position:sticky;top:0;z-index:100;
  display:flex;align-items:center;gap:1rem;justify-content:space-between;
  flex-wrap:wrap;padding:.85rem 0;margin-bottom:1.5rem;
  background:linear-gradient(180deg,rgba(2,6,23,.95) 0,rgba(2,6,23,.7) 100%);
  backdrop-filter:blur(12px);border-bottom:1px solid var(--line2);
  border-radius:0 0 var(--radius) var(--radius);
}
.brand{
  font-weight:700;font-size:1.15rem;color:var(--accent);text-decoration:none;
  letter-spacing:.03em;display:flex;align-items:center;gap:.5rem;
}
.brand::before{content:"";width:8px;height:8px;border-radius:50%;background:var(--accent);box-shadow:0 0 12px var(--accent)}
.nav-links{display:flex;flex-wrap:wrap;gap:.4rem}
.nav-link{
  color:var(--muted);text-decoration:none;font-size:.85rem;font-weight:500;
  padding:.45rem .9rem;border:1px solid transparent;border-radius:999px;
  transition:all var(--transition);position:relative;overflow:hidden;
}
.nav-link::before{content:"";position:absolute;inset:0;background:var(--accent);opacity:0;transition:opacity var(--transition)}
.nav-link:hover{color:var(--text);border-color:var(--line)}
.nav-link:hover::before{opacity:.08}
.nav-link.active{color:var(--accent);border-color:var(--accent)}
.nav-link.active::before{opacity:.12}
.top,.page-head{border-bottom:1px solid var(--line);padding:0 0 1.25rem;margin-bottom:1.5rem}
.eyebrow{color:var(--muted);font-size:.7rem;text-transform:uppercase;letter-spacing:.18em;margin:0 0 .4rem;font-weight:600}
.lead{color:var(--muted);max-width:62rem;margin:.75rem 0 0;font-size:.95rem;line-height:1.6}
.meta{color:var(--muted);font-size:.8rem;margin:.6rem 0 0;word-break:break-all}
.badges{display:flex;flex-wrap:wrap;gap:.5rem;margin-top:.85rem}
.badge{
  display:inline-flex;align-items:center;gap:.35rem;
  border:1px solid var(--line);border-radius:999px;padding:.2rem .75rem;
  font-size:.78rem;font-weight:500;color:var(--muted);background:var(--card);
  transition:all var(--transition);
}
.badge:hover{border-color:var(--line3);background:var(--card2)}
.badge.ok{color:var(--accent);border-color:var(--accent);background:rgba(34,197,94,.12)}
.badge.warn{color:var(--warn);border-color:var(--warn);background:rgba(245,158,11,.12)}
.badge.info{color:var(--info);border-color:var(--info);background:rgba(56,189,248,.12)}
.stats{display:grid;grid-template-columns:repeat(auto-fit,minmax(10rem,1fr));gap:.85rem;margin-bottom:1.5rem}
.stat{
  background:linear-gradient(145deg,var(--card) 0,var(--card2) 100%);
  border:1px solid var(--line);border-radius:var(--radius);
  padding:1rem 1.25rem;display:flex;flex-direction:column;gap:.35rem;
  transition:all var(--transition);position:relative;overflow:hidden;
}
.stat::before{content:"";position:absolute;top:0;left:0;right:0;height:3px;background:linear-gradient(90deg,var(--accent),var(--info));opacity:0;transition:opacity var(--transition)}
.stat:hover{border-color:var(--line3);transform:translateY(-2px);box-shadow:var(--shadow)}
.stat:hover::before{opacity:1}
.stat-value{font-size:2rem;font-weight:700;color:var(--text);line-height:1.1}
.stat-label{color:var(--muted);font-size:.7rem;text-transform:uppercase;letter-spacing:.1em;font-weight:600}
.stat.alert .stat-value{color:var(--warn)}
.grid{display:grid;grid-template-columns:repeat(auto-fit,minmax(22rem,1fr));gap:1.25rem}
section,.panel,.form-card,.result-panel,.empty-panel{
  background:linear-gradient(145deg,var(--card) 0,var(--card2) 100%);
  border:1px solid var(--line);border-radius:var(--radius);
  padding:1.25rem 1.5rem;transition:all var(--transition);
}
section.wide{grid-column:1/-1}
section:hover,.panel:hover,.form-card:hover,.result-panel:hover{
  border-color:var(--line3);box-shadow:var(--shadow);
}
.panel,.form-card,.result-panel,.empty-panel{margin-top:1.25rem}
ul{margin:0;padding-left:0;list-style:none}
li{margin:.4rem 0;padding-left:1.5rem;position:relative;color:var(--text2)}
li::before{content:"▸";position:absolute;left:0;color:var(--accent);font-size:.8em;line-height:1.2}
dl{margin:0;display:grid;grid-template-columns:max-content 1fr;gap:.4rem 1.25rem}
dt{color:var(--muted);font-size:.9rem}
dd{margin:0;word-break:break-word;color:var(--text2)}
code{
  background:var(--card3);border:1px solid var(--line);border-radius:.35rem;
  padding:.1rem .5rem;color:var(--text);font-size:.85em;font-family:inherit;
}
.cite{
  display:inline-flex;align-items:center;gap:.25rem;margin-left:.5rem;
  padding:.1rem .5rem;border-radius:.3rem;background:var(--card3);
  color:var(--muted);font-size:.7rem;font-weight:500;vertical-align:middle;
  border:1px solid var(--line2);transition:all var(--transition);
}
.cite:hover{background:var(--card2);border-color:var(--line);color:var(--text2)}
.empty{color:var(--muted);font-style:italic;padding:1rem 0}
.chips{display:flex;flex-wrap:wrap;gap:.5rem}
.chips li{padding-left:0;margin:0}
.chips li::before{content:none}
.chips code{background:var(--card3);border-color:var(--line2);padding:.25rem .65rem;font-size:.8rem}
.group{border-top:1px solid var(--line);padding-top:.8rem;margin-top:.8rem}
.group:first-of-type{border-top:0;margin-top:0;padding-top:0}
.group-head{
  display:flex;align-items:center;gap:.75rem;margin-bottom:.5rem;flex-wrap:wrap;
}
.count{
  background:var(--card3);border:1px solid var(--line2);border-radius:999px;
  padding:.1rem .65rem;font-size:.75rem;font-weight:600;color:var(--text);
}
details summary{
  cursor:pointer;color:var(--muted);margin:.5rem 0;font-size:.85rem;
  padding:.25rem 0;transition:color var(--transition);list-style:none;
}
details summary::-webkit-details-marker{display:none}
details summary::before{content:"▸ ";display:inline-block;transition:transform var(--transition);color:var(--accent)}
details[open] summary::before{transform:rotate(90deg)}
details summary:hover{color:var(--text)}
footer{color:var(--muted);font-size:.75rem;text-align:center;margin-top:3rem;padding-top:1.5rem;border-top:1px solid var(--line2)}
:focus-visible{outline:2px solid var(--focus);outline-offset:2px}
.notice{
  border:1px solid var(--line);border-left-width:4px;border-radius:var(--radius-sm);
  padding:.85rem 1.1rem;margin:0 0 1.25rem;background:var(--card);font-size:.9rem;line-height:1.6;
  animation:slideIn var(--transition) ease-out;
}
@keyframes slideIn{from{opacity:0;transform:translateY(-4px)}to{opacity:1;transform:translateY(0)}}
.notice.danger{border-left-color:var(--danger);background:rgba(248,113,113,.08);color:#FECACA}
.notice.warn{border-left-color:var(--warn);background:rgba(245,158,11,.08);color:#FDE68A}
.notice.success{border-left-color:var(--accent);background:rgba(34,197,94,.08);color:#BBF7D0}
.form-card{display:flex;flex-direction:column;gap:1.1rem}
.field-row{display:grid;grid-template-columns:repeat(auto-fit,minmax(16rem,1fr));gap:1rem}
.field{display:flex;flex-direction:column;gap:.4rem;color:var(--muted);font-size:.8rem;font-weight:500}
.field span{text-transform:uppercase;letter-spacing:.08em;font-size:.7rem}
input[type="text"],input:not([type]){
  width:100%;background:var(--bg);color:var(--text);
  border:1px solid var(--line);border-radius:var(--radius-sm);
  padding:.75rem .9rem;font:inherit;font-size:.95rem;transition:all var(--transition);
}
input[type="text"]:hover,input:not([type]):hover{border-color:var(--line3)}
input[type="text"]:focus,input:not([type]):focus{
  border-color:var(--accent);box-shadow:0 0 0 3px rgba(34,197,94,.2);outline:none;
}
.btn{
  align-self:flex-start;display:inline-flex;align-items:center;justify-content:center;gap:.5rem;
  text-decoration:none;background:linear-gradient(135deg,var(--accent),var(--accent2));
  color:#04130A;border:1px solid var(--accent2);border-radius:var(--radius-sm);
  padding:.7rem 1.25rem;font:inherit;font-weight:700;font-size:.9rem;
  cursor:pointer;transition:all var(--transition);position:relative;overflow:hidden;
}
.btn::before{content:"";position:absolute;inset:0;background:linear-gradient(135deg,var(--accent2),var(--accent));opacity:0;transition:opacity var(--transition)}
.btn:hover{transform:translateY(-1px);box-shadow:0 4px 16px rgba(34,197,94,.3);border-color:var(--accent)}
.btn:hover::before{opacity:1}
.btn:active{transform:translateY(0);box-shadow:var(--shadow-sm)}
.btn:focus-visible{outline:2px solid var(--focus);outline-offset:2px}
.btn.secondary{
  background:transparent;color:var(--text);border-color:var(--line);
}
.btn.secondary::before{background:var(--card3)}
.btn.secondary:hover{border-color:var(--accent);color:var(--accent);background:transparent}
.btn.secondary:hover::before{opacity:.15}
.actions{display:flex;flex-wrap:wrap;gap:.75rem;margin-top:1.25rem}
.check{
  display:flex;align-items:flex-start;gap:.75rem;color:var(--text2);
  font-size:.9rem;cursor:pointer;line-height:1.6;padding:.25rem 0;
}
.check input{
  margin-top:.15rem;accent-color:var(--accent);
  width:1.15rem;height:1.15rem;flex:0 0 auto;cursor:pointer;
  border:1px solid var(--line);border-radius:.25rem;background:var(--bg);
  transition:all var(--transition);
}
.check input:hover{border-color:var(--accent)}
.check input:focus-visible{outline:2px solid var(--focus);outline-offset:2px}
.dossier,.summary-md{
  background:var(--bg);border:1px solid var(--line);border-radius:var(--radius-sm);
  padding:1rem 1.25rem;margin:.75rem 0 0;overflow-x:auto;
  white-space:pre-wrap;word-break:break-word;font-family:"JetBrains Mono",ui-monospace,SFMono-Regular,Consolas,monospace;
  font-size:.8rem;line-height:1.7;color:#DCE7F5;max-height:36rem;
  box-shadow:inset 0 2px 8px rgba(0,0,0,.3);
}
.explanation p{
  padding:.7rem 1rem;border-left:3px solid var(--accent);
  background:var(--card3);border-radius:0 var(--radius-sm) var(--radius-sm) 0;
  margin:.6rem 0;animation:fadeIn var(--transition) ease-out;
}
@keyframes fadeIn{from{opacity:0;transform:translateX(-8px)}to{opacity:1;transform:translateX(0)}}
.result-head{display:flex;align-items:center;justify-content:space-between;gap:.75rem;flex-wrap:wrap;margin-bottom:.5rem}
.result-head h2{margin:0}
.history-list{margin:0;padding:0;list-style:none}
.history-list li{padding:0;margin:0;position:static}
.history-list li::before{content:none}
.entry{
  display:grid;grid-template-columns:auto 1fr;gap:1rem;padding:1rem 0;border-top:1px solid var(--line2);
  transition:all var(--transition);align-items:start;
}
.entry:first-child{border-top:0;padding-top:0}
.entry:hover{background:rgba(34,197,94,.03);margin:0 -1rem;padding:1rem 1rem;border-radius:var(--radius-sm)}
.entry-dot{
  width:.7rem;height:.7rem;border-radius:50%;margin-top:.4rem;flex:0 0 auto;
  box-shadow:0 0 0 4px rgba(56,189,248,.15);transition:all var(--transition);
}
.entry-dot.explain{background:var(--accent);box-shadow:0 0 0 4px rgba(34,197,94,.15)}
.entry-dot.export{background:var(--warn);box-shadow:0 0 0 4px rgba(245,158,11,.15)}
.entry:hover .entry-dot{transform:scale(1.2)}
.entry-top{display:flex;align-items:center;gap:.65rem;flex-wrap:wrap}
.action-pill{
  font-size:.7rem;text-transform:uppercase;letter-spacing:.08em;font-weight:600;
  color:var(--text);border:1px solid var(--line);border-radius:999px;
  padding:.15rem .65rem;background:var(--card2);transition:all var(--transition);
}
.entry:hover .action-pill{border-color:var(--accent);color:var(--accent)}
.entry-body p{margin:.4rem 0 0;word-break:break-word;color:var(--text2);line-height:1.6}
.entry-hash{color:var(--muted);font-size:.7rem;font-family:ui-monospace,monospace}
.text-link{color:var(--info);transition:color var(--transition)}
.text-link:hover{color:var(--accent)}
/* Progress indicator for loading states */
.loading{opacity:.6;pointer-events:none}
.loading::after{
  content:"";position:absolute;top:50%;left:50%;width:1.5rem;height:1.5rem;
  margin:-.75rem 0 0 -.75rem;border:2px solid var(--line);border-top-color:var(--accent);
  border-radius:50%;animation:spin .8s linear infinite;
}
@keyframes spin{to{transform:rotate(360deg)}}
@media (max-width:640px){
  body{padding:0 .85rem 2rem}.nav{gap:.6rem;padding:.7rem 0}
  .brand{font-size:1rem}.nav-link{font-size:.8rem;padding:.35rem .7rem}
  .grid{grid-template-columns:1fr}dl{grid-template-columns:1fr;gap:.3rem .5rem}
  .entry{grid-template-columns:1fr;gap:.75rem}.entry-dot{display:none}
  .stats{grid-template-columns:repeat(2,1fr)}
  .field-row{grid-template-columns:1fr}
  h1{font-size:clamp(1.6rem,6vw,2.2rem)}
  section,.panel,.form-card,.result-panel,.empty-panel{padding:1rem 1.1rem}
}
"#;

pub fn document_start(title: &str) -> String {
    format!(
        "<!doctype html>\n<html lang=\"es\">\n<head>\n<meta charset=\"utf-8\">\n<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n<title>{}</title>\n<style>{}</style>\n</head>\n<body>\n",
        escape_html(title),
        STYLE
    )
}

pub fn nav(active: &str) -> String {
    let mut out = String::from(
        "<nav class=\"nav\" aria-label=\"Secciones\">\n<a class=\"brand\" href=\"/\">lupa</a>\n<div class=\"nav-links\">\n",
    );
    for (href, label, key) in NAV_ITEMS {
        let class = if key == active {
            "nav-link active"
        } else {
            "nav-link"
        };
        out.push_str(&format!(
            "<a class=\"{class}\" href=\"{href}\"{}>{}</a>\n",
            if key == active {
                " aria-current=\"page\""
            } else {
                ""
            },
            escape_html(label)
        ));
    }
    out.push_str("</div>\n</nav>\n");
    out
}

pub fn document_end(footer: &str) -> String {
    format!(
        "<footer>{}</footer>\n</main>\n</body>\n</html>\n",
        escape_html(footer)
    )
}

/// Último segmento de la ruta del repo, con `/` o `\\` como separador.
pub fn repo_name(repo_id: &str) -> &str {
    repo_id
        .trim_end_matches(['/', '\\'])
        .rsplit(['/', '\\'])
        .next()
        .filter(|name| !name.is_empty())
        .unwrap_or(repo_id)
}
