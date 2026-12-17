//! Trilingual page for ARA 1103 (EN default, PT, ES): warm amber lamp on
//! dark plum, wind-down checklist that dims the lamp as steps are checked.
pub const PAGE: &str = r#"<!doctype html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 1103 — Healthy Sleep Support</title>
<style>
*{box-sizing:border-box}body{margin:0;font-family:system-ui,sans-serif;background:radial-gradient(900px 560px at 18% -12%,#5b2a6e,transparent),radial-gradient(820px 520px at 112% 112%,#3d1a4d,transparent),#1d0f24;color:#fdf3e3}
.wrap{max-width:1180px;margin:auto;padding:22px}header{display:flex;flex-wrap:wrap;gap:14px;align-items:center;justify-content:space-between}
.pill{display:inline-flex;gap:6px;background:rgba(255,255,255,.07);border:1px solid rgba(255,255,255,.15);border-radius:999px;padding:6px;backdrop-filter:blur(12px)}
.pill button{border:0;border-radius:999px;padding:8px 16px;background:transparent;color:#f7e3c2;font-weight:700;cursor:pointer}
.pill button.on{background:linear-gradient(90deg,#f5b544,#ffcf87);color:#3a1c05}
h1{font-size:clamp(30px,5vw,52px);margin:18px 0 4px}.sub{color:#e3c9e8;max-width:760px;line-height:1.55}
.grid{display:grid;grid-template-columns:minmax(280px,400px) 1fr;gap:18px;margin-top:18px}
@media(max-width:820px){.grid{grid-template-columns:1fr}}
.card{background:rgba(255,255,255,.06);border:1px solid rgba(255,255,255,.13);border-radius:26px;padding:22px;backdrop-filter:blur(14px)}
.lampstage{position:relative;text-align:center;padding:8px 0 2px}
.glow{position:absolute;left:50%;top:6px;width:300px;height:300px;transform:translateX(-50%);border-radius:50%;background:radial-gradient(circle,rgba(245,181,68,.75),rgba(245,181,68,.22) 45%,transparent 70%);transition:opacity .6s;pointer-events:none}
.shade{position:relative;width:190px;height:118px;margin:34px auto 0;background:linear-gradient(180deg,#ffcf87,#f5b544 70%,#d98a2b);clip-path:polygon(24% 0,76% 0,100% 100%,0 100%);border-radius:8px}
.stem{width:12px;height:92px;margin:0 auto;background:linear-gradient(90deg,#8a5a1d,#f5b544,#8a5a1d)}
.base{width:150px;height:18px;margin:0 auto;background:linear-gradient(90deg,#6b4213,#d98a2b,#6b4213);border-radius:99px}
.clock{font-size:64px;font-weight:800;letter-spacing:1px;margin:14px 0 0;color:#ffcf87}
.clocklab{color:#e3c9e8;margin:2px 0 14px}
.bar{height:14px;border-radius:99px;background:rgba(255,255,255,.14);overflow:hidden}
.bar i{display:block;height:100%;width:0;background:linear-gradient(90deg,#f5b544,#ffcf87);transition:width .5s}
.progresslab{color:#f7e3c2;font-weight:700;margin-top:10px}
label{display:block;font-weight:700;margin:16px 0 6px;color:#f7e3c2}
input[type=time],input[type=number]{background:#2a1436;color:#fdf3e3;border:1px solid rgba(255,255,255,.25);border-radius:14px;padding:10px 14px;font-size:17px}
input[type=range]{width:100%;accent-color:#f5b544}
.rowflex{display:flex;flex-wrap:wrap;gap:14px;align-items:end}
.chips{display:flex;flex-wrap:wrap;gap:9px;margin-top:8px}
.chip{border:1px solid rgba(255,207,135,.45);background:rgba(255,255,255,.05);color:#f7e3c2;border-radius:999px;padding:9px 15px;font-weight:600;cursor:pointer}
.chip.on{background:linear-gradient(90deg,#f5b544,#ffcf87);color:#3a1c05;border-color:transparent}
.btn{border:0;border-radius:999px;padding:13px 26px;font-weight:800;font-size:16px;background:linear-gradient(90deg,#f5b544,#ffcf87);color:#3a1c05;cursor:pointer;margin-top:20px}
.step{display:flex;flex-wrap:wrap;gap:12px;align-items:center;padding:14px 16px;border-radius:18px;background:rgba(255,255,255,.055);margin-top:10px;border:1px solid rgba(255,255,255,.09)}
.step.done{opacity:.55}.step.done .sname{text-decoration:line-through}
.step input[type=checkbox]{width:24px;height:24px;accent-color:#f5b544;flex:none}
.stime{font-weight:800;color:#ffcf87;font-size:19px;min-width:64px}
.sname{flex:1 1 220px;line-height:1.4}
.sdur{background:rgba(245,181,68,.18);color:#ffcf87;border-radius:999px;padding:5px 12px;font-weight:700;white-space:nowrap}
.stats{display:flex;flex-wrap:wrap;gap:12px;margin-top:14px}
.stat{flex:1 1 140px;background:rgba(255,255,255,.06);border:1px solid rgba(255,255,255,.1);border-radius:20px;padding:14px}
.stat b{font-size:30px;display:block;color:#ffcf87}.stat span{color:#e3c9e8;font-size:13px}
ul.tips{line-height:1.65;color:#f3e2f5;padding-left:20px}
.note{color:#d9bfe0;font-size:14px;line-height:1.6;margin-top:16px}
.doneall{color:#ffcf87;font-weight:800;font-size:18px;margin-top:14px}
</style></head><body><div class="wrap">
<header><div class="pill"><strong style="padding:8px 10px">ARA 1103</strong></div>
<nav class="pill"><button data-lang="en">EN</button><button data-lang="pt">PT</button><button data-lang="es">ES</button></nav></header>
<h1 data-i18n="title"></h1><p class="sub" data-i18n="subtitle"></p>
<div class="grid">
<section class="card"><div class="lampstage"><div class="glow" id="glow"></div>
<div class="shade"></div><div class="stem"></div><div class="base"></div></div>
<div style="text-align:center"><div class="clock" id="clock">23:00</div>
<p class="clocklab" data-i18n="lightsOut"></p>
<div class="bar"><i id="progressfill"></i></div>
<p class="progresslab" id="progresslab"></p><p class="doneall" id="doneall"></p></div>
<div class="stats">
<div class="stat"><b id="statstart">–</b><span data-i18n="startAt"></span></div>
<div class="stat"><b id="stattotal">–</b><span data-i18n="totalMin"></span></div>
<div class="stat"><b id="statrec">–</b><span data-i18n="recommended"></span></div>
</div><p class="note" id="adequacy"></p></section>
<section class="card"><h2 data-i18n="formTitle"></h2>
<div class="rowflex"><div><label data-i18n="bedtime"></label><input type="time" id="bedtime" value="23:00"></div>
<div style="flex:1 1 200px"><label><span data-i18n="minutes"></span>: <span id="minutesval">75</span></label>
<input type="range" id="minutes" min="15" max="180" step="5" value="75"></div>
<div style="flex:1 1 160px"><label><span data-i18n="tension"></span>: <span id="tensionval">7</span>/10</label>
<input type="range" id="tension" min="0" max="10" step="1" value="7"></div></div>
<label data-i18n="needs"></label><div class="chips" id="chips"></div>
<button class="btn" id="build" data-i18n="build"></button><p class="note" id="msg"></p>
<h2 data-i18n="checklist"></h2><div id="steps"></div>
<h3 data-i18n="tipsTitle"></h3><ul class="tips" id="tips"></ul></section>
</div>
<p class="note" data-i18n="limits"></p></div>
<script>
const NEEDS=["screens_off","prep_tomorrow","warm_shower","warm_drink","stretching","journal","breathing","reading","cool_room"];
const I18N={
en:{title:"Healthy Sleep Support",subtitle:"A warm lamp on a plum-dark evening: tell it your lights-out time, the minutes you have and how wired you feel, and it builds a timed wind-down checklist you can tick off as the lamp dims. Private and offline.",lightsOut:"lights out",startAt:"wind-down starts",totalMin:"minutes of routine",recommended:"recommended minutes",formTitle:"Your evening",bedtime:"Lights-out time",minutes:"Minutes available",tension:"Tension level",needs:"What do you need tonight?",build:"Build my routine",checklist:"Wind-down checklist",tipsTitle:"Gentle tips",progress:"steps done",doneAll:"All done — lamp off, good night.",minUnit:"min",short:"This window is shorter than ideal for your tension level; even a short routine helps, and starting earlier helps more.",enough:"This window fits your tension level well.",generous:"A generous window — enjoy the slower pace.",ok:"Routine updated.",err:"Check the time and values, then try again.",limits:"Honest limits: practical wind-down support based on what you tell it. It does not diagnose anything and does not replace a healthcare professional. If sleep problems persist — loud snoring, breathing pauses, or weeks of insomnia — please talk to a doctor.",dim_lights:"Dim the house lights",screens_off:"Screens off, phone charging far away",prep_tomorrow:"Prep tomorrow: clothes, bag, short list",warm_shower:"Warm shower, no rush",warm_drink:"Warm caffeine-free drink",stretching:"Gentle stretching, no strain",journal:"Brain-dump on paper: loose ends and worries",breathing:"Slow breathing: in for 4, out for 6",reading:"Light paper reading, low light",cool_room:"Cool, dark, quiet bedroom",lights_out:"In bed, lamp off",tip_start_earlier:"Start earlier when you can: a longer wind-down beats a rushed one.",tip_screens:"Consider screens off for the last stretch — bright light and feeds keep the mind alert.",tip_breathing:"Tension is high tonight: the longer breathing step is there on purpose, go slow.",tip_consistent:"A steady lights-out time, even on weekends, makes falling asleep easier over time.",tip_professional:"Persistent sleep trouble deserves a healthcare professional, not just a checklist."},
pt:{title:"Apoio de Sono Saudável",subtitle:"Um abajur quente numa noite ameixa: diga o horário de apagar a luz, os minutos que você tem e o quanto está tenso, e ele monta um checklist de desaceleração com horários para você marcar enquanto o abajur apaga. Privado e offline.",lightsOut:"apagar a luz",startAt:"a desaceleração começa",totalMin:"minutos de rotina",recommended:"minutos recomendados",formTitle:"Sua noite",bedtime:"Horário de apagar a luz",minutes:"Minutos disponíveis",tension:"Nível de tensão",needs:"Do que você precisa hoje à noite?",build:"Montar minha rotina",checklist:"Checklist de desaceleração",tipsTitle:"Dicas gentis",progress:"passos feitos",doneAll:"Tudo feito — abajur apagado, boa noite.",minUnit:"min",short:"Esta janela é mais curta que o ideal para o seu nível de tensão; mesmo uma rotina curta ajuda, e começar antes ajuda mais.",enough:"Esta janela combina bem com o seu nível de tensão.",generous:"Uma janela generosa — aproveite o ritmo mais lento.",ok:"Rotina atualizada.",err:"Confira o horário e os valores e tente de novo.",limits:"Limites honestos: apoio prático de desaceleração a partir do que você informa. Não faz diagnóstico e não substitui um profissional de saúde. Se os problemas de sono persistirem — ronco alto, pausas na respiração ou semanas de insônia — procure um médico.",dim_lights:"Diminuir as luzes da casa",screens_off:"Desligar telas e deixar o celular carregando longe",prep_tomorrow:"Preparar o amanhã: roupa, bolsa e lista curta",warm_shower:"Banho morno sem pressa",warm_drink:"Bebida quente sem cafeína",stretching:"Alongamento leve, sem esforço",journal:"Esvaziar a cabeça no papel: pendências e preocupações",breathing:"Respiração lenta: inspirar 4, expirar 6",reading:"Leitura leve em papel, luz baixa",cool_room:"Quarto fresco, escuro e silencioso",lights_out:"Na cama, abajur apagado",tip_start_earlier:"Comece antes quando puder: desacelerar com calma vence a pressa.",tip_screens:"Considere desligar as telas no trecho final — luz forte e feeds mantêm a mente alerta.",tip_breathing:"A tensão está alta hoje: o passo de respiração mais longo é de propósito, vá devagar.",tip_consistent:"Um horário estável de apagar a luz, até no fim de semana, facilita pegar no sono com o tempo.",tip_professional:"Problema de sono persistente merece um profissional de saúde, não só um checklist."},
es:{title:"Apoyo al Sueño Saludable",subtitle:"Una lámpara cálida en una noche ciruela: dile tu hora de apagar la luz, los minutos que tienes y cuán tenso te sientes, y arma una lista de desaceleración con horarios para marcar mientras la lámpara se apaga. Privado y sin conexión.",lightsOut:"apagar la luz",startAt:"la desaceleración empieza",totalMin:"minutos de rutina",recommended:"minutos recomendados",formTitle:"Tu noche",bedtime:"Hora de apagar la luz",minutes:"Minutos disponibles",tension:"Nivel de tensión",needs:"¿Qué necesitas esta noche?",build:"Armar mi rutina",checklist:"Lista de desaceleración",tipsTitle:"Consejos suaves",progress:"pasos hechos",doneAll:"Todo hecho — lámpara apagada, buenas noches.",minUnit:"min",short:"Esta ventana es más corta que lo ideal para tu nivel de tensión; incluso una rutina corta ayuda, y empezar antes ayuda más.",enough:"Esta ventana encaja bien con tu nivel de tensión.",generous:"Una ventana generosa — disfruta el ritmo más lento.",ok:"Rutina actualizada.",err:"Revisa la hora y los valores e inténtalo de nuevo.",limits:"Límites honestos: apoyo práctico de desaceleración a partir de lo que indicas. No hace diagnósticos y no sustituye a un profesional de salud. Si los problemas de sueño persisten — ronquidos fuertes, pausas al respirar o semanas de insomnio — consulta a un médico.",dim_lights:"Bajar las luces de casa",screens_off:"Apagar pantallas y dejar el móvil cargando lejos",prep_tomorrow:"Preparar mañana: ropa, bolso y lista corta",warm_shower:"Ducha tibia sin prisa",warm_drink:"Bebida caliente sin cafeína",stretching:"Estiramiento suave, sin esfuerzo",journal:"Vaciar la cabeza en papel: pendientes y preocupaciones",breathing:"Respiración lenta: inhalar 4, exhalar 6",reading:"Lectura ligera en papel, luz baja",cool_room:"Cuarto fresco, oscuro y silencioso",lights_out:"En la cama, lámpara apagada",tip_start_earlier:"Empieza antes cuando puedas: desacelerar con calma vence a la prisa.",tip_screens:"Considera apagar las pantallas en el tramo final — la luz fuerte y los feeds mantienen la mente alerta.",tip_breathing:"La tensión es alta hoy: el paso de respiración más largo es a propósito, ve despacio.",tip_consistent:"Una hora estable de apagar la luz, incluso el fin de semana, facilita dormirse con el tiempo.",tip_professional:"Un problema de sueño persistente merece un profesional de salud, no solo una lista."}};
let lang=localStorage.getItem("ara1103-lang")||"en"; if(!I18N[lang])lang="en";
let data=null; const checked=new Set();
const picked=new Set(["screens_off","prep_tomorrow","warm_shower","journal","breathing","reading","cool_room"]);
function el(id){return document.getElementById(id);}
function renderChips(){const t=I18N[lang];
 el("chips").innerHTML=NEEDS.map(n=>'<button class="chip'+(picked.has(n)?" on":"")+'" data-need="'+n+'">'+t[n]+'</button>').join("");
 document.querySelectorAll("[data-need]").forEach(b=>b.onclick=()=>{picked.has(b.dataset.need)?picked.delete(b.dataset.need):picked.add(b.dataset.need);renderChips();});}
function render(){if(!data)return;const t=I18N[lang];
 el("clock").textContent=data.bedtime; el("statstart").textContent=data.start;
 el("stattotal").textContent=data.total; el("statrec").textContent=data.recommended;
 el("adequacy").textContent=t[data.adequacy];
 el("steps").innerHTML=data.steps.map((s,i)=>'<div class="step'+(checked.has(i)?" done":"")+'"><input type="checkbox" data-step="'+i+'"'+(checked.has(i)?" checked":"")+'><span class="stime">'+s.start+'</span><span class="sname">'+t[s.id]+'</span><span class="sdur">'+s.duration+" "+t.minUnit+"</span></div>").join("");
 document.querySelectorAll("[data-step]").forEach(c=>c.onchange=()=>{c.checked?checked.add(+c.dataset.step):checked.delete(+c.dataset.step);render();});
 el("tips").innerHTML=data.tips.map(x=>"<li>"+t[x]+"</li>").join("");
 const total=data.steps.length,done=checked.size,pct=total?Math.round(done/total*100):0;
 el("progressfill").style.width=pct+"%";
 el("progresslab").textContent=done+"/"+total+" "+t.progress+" · "+pct+"%";
 el("glow").style.opacity=String(1-0.85*(total?done/total:0));
 el("doneall").textContent=(total&&done===total)?t.doneAll:"";}
function apply(){document.documentElement.lang=lang==="pt"?"pt-BR":lang;
 document.querySelectorAll("[data-i18n]").forEach(e=>e.textContent=I18N[lang][e.dataset.i18n]);
 document.querySelectorAll("[data-lang]").forEach(b=>b.classList.toggle("on",b.dataset.lang===lang));
 renderChips(); render();}
document.querySelectorAll("[data-lang]").forEach(b=>b.onclick=()=>{lang=b.dataset.lang;localStorage.setItem("ara1103-lang",lang);apply();});
el("minutes").oninput=e=>el("minutesval").textContent=e.target.value;
el("tension").oninput=e=>el("tensionval").textContent=e.target.value;
el("build").onclick=async()=>{try{
 const body=JSON.stringify({bedtime:el("bedtime").value,minutes:+el("minutes").value,tension:+el("tension").value,needs:[...picked]});
 const r=await fetch("/api/plan",{method:"POST",headers:{"Content-Type":"application/json"},body});
 if(!r.ok)throw 0; data=await r.json(); checked.clear(); render(); el("msg").textContent=I18N[lang].ok;}
 catch(e){el("msg").textContent=I18N[lang].err;}};
fetch("/api/demo").then(r=>r.json()).then(d=>{data=d;apply();});
apply();
</script></body></html>
"#;
