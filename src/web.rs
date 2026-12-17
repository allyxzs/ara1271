//! Trilingual page for ARA 1271 (EN default, PT, ES) — fuchsia funnel diagnosis.
pub const PAGE: &str = r##"<!doctype html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 1271 — Recruitment Consultant</title>
<style>
*{box-sizing:border-box}body{margin:0;font-family:system-ui,sans-serif;background:radial-gradient(900px 520px at 8% -12%,#701a75,transparent),radial-gradient(820px 520px at 112% 112%,#4a044e,transparent),#16041a;color:#fdf4ff}
.wrap{max-width:1180px;margin:auto;padding:22px}header{display:flex;flex-wrap:wrap;gap:14px;align-items:center;justify-content:space-between}
.pill{display:inline-flex;flex-wrap:wrap;gap:6px;background:rgba(255,255,255,.08);border:1px solid rgba(255,255,255,.16);border-radius:999px;padding:6px;backdrop-filter:blur(12px)}
.pill button{border:0;border-radius:999px;padding:8px 16px;background:transparent;color:#fae8ff;font-weight:700;cursor:pointer}
.pill button.on{background:linear-gradient(90deg,#d946ef,#a21caf);color:#fff}
h1{font-size:clamp(30px,5vw,52px);margin:18px 0 4px}.sub{color:#e9c6f5;max-width:760px;line-height:1.55}
.grid{display:grid;grid-template-columns:repeat(auto-fit,minmax(300px,1fr));gap:18px;margin-top:18px}
.card{background:rgba(255,255,255,.07);border:1px solid rgba(255,255,255,.14);border-radius:26px;padding:22px;backdrop-filter:blur(14px)}
.big{font-size:clamp(52px,8vw,84px);font-weight:900;line-height:1;background:linear-gradient(90deg,#f0abfc,#e879f9,#a21caf);-webkit-background-clip:text;background-clip:text;color:transparent}
.kpis{display:grid;grid-template-columns:repeat(auto-fit,minmax(150px,1fr));gap:12px;margin-top:16px}
.kpi{background:rgba(255,255,255,.06);border-radius:18px;padding:14px}.kpi b{font-size:30px;display:block}
.kpi span,.stage small{color:#e9c6f5}
.stage{margin:14px auto 0;border-radius:18px;padding:14px 18px;background:linear-gradient(90deg,rgba(162,28,175,.55),rgba(217,70,239,.28));border:1px solid rgba(240,171,252,.45);text-align:center;min-width:min(280px,100%);transition:width .4s}
.stage.bottleneck{border:2px solid #e879f9;box-shadow:0 0 26px rgba(232,121,249,.75);background:linear-gradient(90deg,rgba(217,70,239,.75),rgba(162,28,175,.45))}
.stage h3{margin:0 0 4px;font-size:20px}.stage .nums{display:flex;flex-wrap:wrap;gap:8px;justify-content:center;margin-top:8px}
.tag{display:inline-block;border-radius:999px;padding:4px 12px;background:rgba(0,0,0,.35);border:1px solid rgba(255,255,255,.25);font-size:13px;font-weight:700}
.tag.hot{background:#e879f9;color:#4a044e;border-color:#e879f9}
.arrow{text-align:center;color:#f0abfc;font-size:18px;line-height:1.2}
ul{line-height:1.7;padding-left:20px}
textarea{width:100%;min-height:150px;border-radius:16px;border:1px solid rgba(255,255,255,.2);background:#1d0522;color:#fdf4ff;padding:14px;font-family:monospace}
.btn{border:0;border-radius:999px;padding:12px 24px;font-weight:800;background:linear-gradient(90deg,#d946ef,#a21caf);color:#fff;cursor:pointer;margin-top:12px}
.note{color:#dfaef0;font-size:14px;line-height:1.55;margin-top:16px}
</style></head><body><div class="wrap">
<header><div class="pill"><strong style="padding:8px 10px">ARA 1271</strong></div>
<nav class="pill"><button data-lang="en">EN</button><button data-lang="pt">PT</button><button data-lang="es">ES</button></nav></header>
<h1 data-i18n="title"></h1><p class="sub" data-i18n="subtitle"></p>
<div class="grid">
<section class="card"><h2 data-i18n="funnel"></h2><div id="funnel"></div></section>
<div>
<section class="card"><h2 data-i18n="health"></h2><div class="big" id="health">–</div>
<p><span class="tag hot" id="grade">–</span></p>
<div class="kpis">
<div class="kpi"><b id="bottleneck">–</b><span data-i18n="bottleneck"></span></div>
<div class="kpi"><b id="overall">–</b><span data-i18n="overall"></span></div>
<div class="kpi"><b id="days">–</b><span data-i18n="totaldays"></span></div>
<div class="kpi"><b id="waiting">–</b><span data-i18n="totalwaiting"></span></div>
</div></section>
<section class="card" style="margin-top:18px"><h2 data-i18n="recommendations"></h2><ul id="recs"></ul></section>
</div></div>
<section class="card" style="margin-top:18px"><h2 data-i18n="try"></h2><p class="note" data-i18n="tryhint"></p>
<textarea id="input"></textarea><br><button class="btn" id="run" data-i18n="analyze"></button><p id="msg" class="note"></p></section>
<p class="note" data-i18n="limits"></p></div>
<script>
const I18N={
en:{title:"Recruitment Consultant",subtitle:"A fuchsia funnel diagnostic for hiring: conversion per stage, the bottleneck that is costing you candidates, funnel health and concrete fixes — private and offline.",funnel:"Hiring funnel by stage",health:"Funnel health (0–100)",bottleneck:"Bottleneck stage",overall:"Overall conversion",totaldays:"Total avg days",totalwaiting:"Candidates waiting",recommendations:"Recommended improvements",try:"Diagnose your funnel",tryhint:"Paste JSON like the example ({\"stages\":[...]}) with name, entered, passed, avg_days and waiting per stage.",analyze:"Diagnose",limits:"Honest limits: a local diagnostic based on numbers you provide. It does not replace an HR professional, does not guarantee any hire, and never decides about people — hiring decisions are human and must respect the law and anti-discrimination rules.",entered:"entered",passed:"passed",conversion:"pass",days:"days avg",waiting:"waiting",dropped:"dropped",bottlenecktag:"BOTTLENECK",healthy:"healthy",fair:"fair",strained:"strained",critical:"critical",low_conversion:"low conversion",slow_stage:"slow stage",long_queue:"long queue",clarify_criteria:"Clarify the pass criteria for the bottleneck stage and publish them to reviewers",structured_scorecard:"Use a structured scorecard so screening decisions are consistent",stage_sla:"Set a response-time SLA per stage with automatic reminders",batch_scheduling:"Batch scheduling to cut calendar ping-pong",triage_queue:"Triage the waiting queue daily, oldest candidates first",add_reviewers:"Add reviewers or interviewers at the bottleneck",review_job_post:"Review the job post and requirements — conversion is very low early on",candidate_updates:"Send status updates to waiting candidates every week",measure_weekly:"Re-measure the funnel weekly and track the bottleneck score",ok:"Diagnosis updated.",err:"Invalid JSON or stage numbers."},
pt:{title:"Consultor de Recrutamento",subtitle:"Diagnóstico fuchsia do funil de contratação: conversão por etapa, o gargalo que está custando candidatos, saúde do funil e correções concretas — privado e offline.",funnel:"Funil de contratação por etapa",health:"Saúde do funil (0–100)",bottleneck:"Etapa gargalo",overall:"Conversão geral",totaldays:"Dias médios totais",totalwaiting:"Candidatos aguardando",recommendations:"Melhorias recomendadas",try:"Diagnostique seu funil",tryhint:"Cole JSON como o exemplo ({\"stages\":[...]}) com name, entered, passed, avg_days e waiting por etapa.",analyze:"Diagnosticar",limits:"Limites honestos: diagnóstico local a partir de números que você fornece. Não substitui um profissional de RH, não garante nenhuma contratação e nunca decide sobre pessoas — decisões de contratação são humanas e devem respeitar a lei e as regras antidiscriminação.",entered:"entraram",passed:"passaram",conversion:"aprovação",days:"dias em média",waiting:"aguardando",dropped:"saíram",bottlenecktag:"GARGALO",healthy:"saudável",fair:"razoável",strained:"sob pressão",critical:"crítico",low_conversion:"conversão baixa",slow_stage:"etapa lenta",long_queue:"fila longa",clarify_criteria:"Esclareça os critérios de aprovação da etapa gargalo e divulgue aos avaliadores",structured_scorecard:"Use uma ficha de avaliação estruturada para decisões consistentes na triagem",stage_sla:"Defina um prazo de resposta por etapa com lembretes automáticos",batch_scheduling:"Agende em lotes para cortar o pingue-pongue de calendário",triage_queue:"Faça triagem diária da fila, candidatos mais antigos primeiro",add_reviewers:"Adicione avaliadores ou entrevistadores no gargalo",review_job_post:"Revise o anúncio e os requisitos da vaga — a conversão inicial está muito baixa",candidate_updates:"Envie atualizações de status aos candidatos em espera toda semana",measure_weekly:"Meça o funil toda semana e acompanhe o score do gargalo",ok:"Diagnóstico atualizado.",err:"JSON ou números das etapas inválidos."},
es:{title:"Consultor de Reclutamiento",subtitle:"Diagnóstico fucsia del embudo de contratación: conversión por etapa, el cuello de botella que te está costando candidatos, salud del embudo y correcciones concretas — privado y sin conexión.",funnel:"Embudo de contratación por etapa",health:"Salud del embudo (0–100)",bottleneck:"Etapa cuello de botella",overall:"Conversión general",totaldays:"Días promedio totales",totalwaiting:"Candidatos en espera",recommendations:"Mejoras recomendadas",try:"Diagnostica tu embudo",tryhint:"Pega JSON como el ejemplo ({\"stages\":[...]}) con name, entered, passed, avg_days y waiting por etapa.",analyze:"Diagnosticar",limits:"Límites honestos: diagnóstico local a partir de números que aportas. No sustituye a un profesional de RR. HH., no garantiza ninguna contratación y nunca decide sobre personas — las decisiones de contratación son humanas y deben respetar la ley y las normas antidiscriminación.",entered:"entraron",passed:"pasaron",conversion:"aprobación",days:"días en promedio",waiting:"en espera",dropped:"salieron",bottlenecktag:"CUELLO DE BOTELLA",healthy:"saludable",fair:"aceptable",strained:"bajo presión",critical:"crítico",low_conversion:"conversión baja",slow_stage:"etapa lenta",long_queue:"cola larga",clarify_criteria:"Aclara los criterios de aprobación de la etapa cuello de botella y compártelos con los evaluadores",structured_scorecard:"Usa una ficha de evaluación estructurada para decisiones consistentes en el filtro",stage_sla:"Define un plazo de respuesta por etapa con recordatorios automáticos",batch_scheduling:"Agenda en lotes para cortar el ping-pong de calendario",triage_queue:"Haz triaje diario de la cola, candidatos más antiguos primero",add_reviewers:"Añade evaluadores o entrevistadores en el cuello de botella",review_job_post:"Revisa el anuncio y los requisitos del puesto — la conversión inicial es muy baja",candidate_updates:"Envía novedades de estado a los candidatos en espera cada semana",measure_weekly:"Mide el embudo cada semana y sigue la puntuación del cuello de botella",ok:"Diagnóstico actualizado.",err:"JSON o números de etapas no válidos."}};
let lang=localStorage.getItem("ara1271-lang")||"en"; if(!I18N[lang])lang="en";
let data=null;
function apply(){document.documentElement.lang=lang==="pt"?"pt-BR":lang;
 document.querySelectorAll("[data-i18n]").forEach(e=>e.textContent=I18N[lang][e.dataset.i18n]);
 document.querySelectorAll("[data-lang]").forEach(b=>b.classList.toggle("on",b.dataset.lang===lang));
 if(data)render();}
function render(){const t=I18N[lang];
 const max=Math.max(...data.stages.map(s=>s.entered));
 document.getElementById("funnel").innerHTML=data.stages.map((s,i)=>
  (i?'<div class="arrow">▼</div>':"")+
  '<div class="stage'+(s.is_bottleneck?" bottleneck":"")+'" style="width:'+Math.max(34,s.entered/max*100)+'%">'+
  "<h3>"+s.name+(s.is_bottleneck?' <span class="tag hot">'+t.bottlenecktag+"</span>":"")+"</h3>"+
  "<small>"+s.entered+" "+t.entered+" · "+s.passed+" "+t.passed+" · "+s.dropped+" "+t.dropped+"</small>"+
  '<div class="nums"><span class="tag">'+(s.conversion*100).toFixed(1)+"% "+t.conversion+'</span>'+
  '<span class="tag">'+s.avg_days.toFixed(1)+" "+t.days+'</span>'+
  '<span class="tag">'+s.waiting+" "+t.waiting+"</span>"+
  s.flags.map(f=>'<span class="tag hot">'+t[f]+"</span>").join("")+"</div></div>").join("");
 document.getElementById("health").textContent=data.health.toFixed(2);
 document.getElementById("grade").textContent=t[data.grade];
 document.getElementById("bottleneck").textContent=data.bottleneck;
 document.getElementById("overall").textContent=(data.overall_conversion*100).toFixed(1)+"%";
 document.getElementById("days").textContent=data.total_days.toFixed(1);
 document.getElementById("waiting").textContent=data.total_waiting;
 document.getElementById("recs").innerHTML=data.recommendations.map(r=>"<li>"+t[r]+"</li>").join("");}
document.querySelectorAll("[data-lang]").forEach(b=>b.onclick=()=>{lang=b.dataset.lang;localStorage.setItem("ara1271-lang",lang);apply();});
document.getElementById("run").onclick=async()=>{try{const r=await fetch("/api/diagnose",{method:"POST",headers:{"Content-Type":"application/json"},body:document.getElementById("input").value});
 if(!r.ok)throw 0; data=await r.json(); render(); document.getElementById("msg").textContent=I18N[lang].ok;}
 catch(e){document.getElementById("msg").textContent=I18N[lang].err;}};
fetch("/api/demo").then(r=>r.json()).then(d=>{data=d;apply();});
document.getElementById("input").value=JSON.stringify({stages:[{name:"Application",entered:480,passed:210,avg_days:3.2,waiting:64},{name:"Screening",entered:210,passed:96,avg_days:6.8,waiting:58}]},null,2);
apply();
</script></body></html>
"##;
