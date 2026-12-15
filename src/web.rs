//! Interface-objeto do ARA 655: uma rotuladora/etiquetadora de preços
//! de mercado — corpo vermelho, gatilho, rolo de etiquetas brancas e a
//! fita de etiquetas impressas saindo com os nomes novos.

pub const PAGINA: &str = r##"<!DOCTYPE html>
<html lang="pt-BR"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 655 — Renomeador em Massa</title>
<style>
*{box-sizing:border-box}
body{margin:0;font-family:Verdana,Geneva,sans-serif;color:#33261d;min-height:100vh;
background:repeating-linear-gradient(90deg,#efe6d4 0 46px,#e7dbc4 46px 48px)}
header{text-align:center;padding:20px 10px 0}
h1{margin:0;font-size:31px;letter-spacing:1px;text-transform:uppercase;color:#8c2f22}
.sub{color:#7a6a55;margin:4px 0 0}
.balcao{max-width:1060px;margin:16px auto 30px;padding:0 14px}
.rotuladora{position:relative;height:330px}
.corpo{position:absolute;left:6%;top:26px;width:430px;max-width:62%;height:190px;
background:linear-gradient(#c94f38,#a83a28);border:5px solid #6e2115;border-radius:44px 90px 30px 30px;
box-shadow:0 16px 26px #0005;color:#fdf6e3;padding:26px 34px}
.corpo b{font-size:23px;letter-spacing:2px}
.corpo p{margin:6px 0 0;font-size:13.5px;color:#f3d9c8}
.rolo{position:absolute;right:44px;top:-34px;width:118px;height:118px;border-radius:50%;
background:repeating-radial-gradient(circle,#fffdf4 0 12px,#e8dfca 12px 15px);
border:6px solid #6e2115;box-shadow:inset 0 0 0 14px #d8cdb0}
.rolo::after{content:"";position:absolute;inset:42px;border-radius:50%;background:#8a6a35}
.cabo{position:absolute;left:96px;top:196px;width:86px;height:118px;
background:linear-gradient(#a83a28,#7c2a1c);border:5px solid #6e2115;border-radius:18px 18px 34px 34px;
transform:rotate(9deg)}
.gatilho{position:absolute;left:178px;top:206px;width:26px;height:86px;background:#33261d;
border-radius:12px;transform:rotate(14deg)}
.fita{position:absolute;left:44%;top:96px;right:2%;display:flex;flex-direction:column;gap:0}
.etiqueta{background:#fffdf4;border:3px solid #b5533c;border-left:10px dashed #b5533c;
padding:9px 14px;font-family:ui-monospace,monospace;font-size:14px;transform:rotate(-1deg)}
.etiqueta.conflito{border-color:#a31621;color:#a31621}
.etiqueta small{display:block;color:#7a6a55;font-size:11.5px}
main{display:grid;grid-template-columns:1fr 1fr;gap:16px}
@media(max-width:820px){main{grid-template-columns:1fr}.fita{left:8%;top:330px;position:relative}
.rotuladora{height:auto;min-height:330px}}
.ficha{background:#fffdf4;border:3px solid #8a6a35;border-radius:10px;padding:16px;
box-shadow:5px 5px 0 #8a6a3555}
.ficha h2{margin-top:0;text-transform:uppercase;letter-spacing:1px;font-size:16px;color:#8c2f22}
textarea,select,input{width:100%;font:inherit;font-size:13.5px;border:2px solid #b3a37e;
border-radius:8px;background:#fff;padding:8px}
textarea{min-height:132px;font-family:ui-monospace,monospace}
label{font-size:13px;color:#7a6a55;display:block;margin:9px 0 4px}
.check{display:flex;gap:8px;align-items:center;margin-top:10px;font-size:13.5px}
.check input{width:auto}
button{background:#b5533c;color:#fdf6e3;border:3px solid #6e2115;border-radius:10px;
padding:11px 18px;font:inherit;font-weight:bold;cursor:pointer;margin-top:12px}
button:hover{background:#c94f38}
.nota{font-size:12.5px;color:#7a6a55}
table{width:100%;border-collapse:collapse;font-size:13px;font-family:ui-monospace,monospace}
td{border-bottom:1px dashed #b3a37e;padding:6px 4px}
</style></head><body>
<header><h1>🏷️ Renomeador em Massa</h1>
<p class="sub">ARA 655 · arquivos renomeados por regras inteligentes — 127.0.0.1:6550, prévia sem tocar em nada</p></header>
<section class="balcao">
<div class="rotuladora" aria-label="Rotuladora de preços de mercado imprimindo etiquetas">
<div class="corpo"><b>ROTULADORA 655</b>
<p>regras inteligentes, prévia com conflitos e manifesto para desfazer</p>
<div class="rolo" aria-hidden="true"></div></div>
<div class="cabo"></div><div class="gatilho"></div>
<div class="fita" id="fita"></div>
</div>
<main>
<section class="ficha"><h2>Arquivos na esteira</h2>
<label for="arquivos">Um nome por linha</label>
<textarea id="arquivos">Foto Férias Praia.JPG
Foto Férias Montanha.JPG
PRAIA.jpg
praia.JPG
Relatório Final (2).pdf
IMG_2041.png
ja-esta-bom.txt</textarea>
<label for="padrao">Padrão ({nome} {n} {data} {ext}) — vazio mantém o nome</label>
<input id="padrao" placeholder="ex.: ferias-{n}">
<label for="prefixo">Prefixo</label>
<input id="prefixo" placeholder="ex.: 2026-">
<label for="caixa">Caixa</label>
<select id="caixa"><option value="manter">manter</option>
<option value="minusculas" selected>minúsculas</option>
<option value="maiusculas">MAIÚSCULAS</option>
<option value="titulo">Título</option></select>
<label class="check"><input type="checkbox" id="acentos" checked> remover acentos</label>
<label class="check"><input type="checkbox" id="espacos" checked> trocar espaços por hífen</label>
<button id="gatilho">Apertar o gatilho (prévia)</button>
<p class="nota">Prévia 100% local: nenhum arquivo real é tocado aqui. Renomear de
verdade só no comando <code>renomear --aplicar</code>, com manifesto de desfazer.</p>
</section>
<section class="ficha"><h2>Etiquetas impressas</h2>
<div id="resultado"><p class="nota">Aperte o gatilho para imprimir a prévia.</p></div>
</section>
</main>
</section>
<script>
const esc=s=>String(s).replace(/[&<>"]/g,c=>({'&':'&amp;','<':'&lt;','>':'&gt;','"':'&quot;'}[c]));
function mostrar(d){
 document.getElementById('fita').innerHTML=d.itens.slice(0,4).map(i=>
  '<div class="etiqueta'+(i.conflito?' conflito':'')+'">'+esc(i.novo)+
  '<small>de: '+esc(i.original)+(i.conflito?' · ⚠ conflito':'')+'</small></div>').join('');
 document.getElementById('resultado').innerHTML=
  '<p><b>'+d.total+' arquivos · '+d.renomeados+' renomeados · '+d.iguais+
  ' iguais · '+d.conflitos+' em conflito</b></p><table>'+
  d.itens.map(i=>'<tr><td>'+esc(i.original)+'</td><td>→</td><td>'+esc(i.novo)+
   (i.conflito?'<br><span style="color:#a31621">⚠ '+esc(i.conflito)+'</span>':'')+
   '</td></tr>').join('')+'</table>';
}
fetch('/api/demo').then(r=>r.json()).then(mostrar);
document.getElementById('gatilho').onclick=async()=>{
 const regras={padrao:document.getElementById('padrao').value,
  prefixo:document.getElementById('prefixo').value,
  caixa:document.getElementById('caixa').value,
  remover_acentos:document.getElementById('acentos').checked,
  trocar:document.getElementById('espacos').checked?[[" ","-"]]:[]};
 const arquivos=document.getElementById('arquivos').value.split('\n')
  .map(s=>s.trim()).filter(Boolean);
 const r=await fetch('/api/previa',{method:'POST',
  headers:{'content-type':'application/json'},
  body:JSON.stringify({arquivos,regras})});
 const d=await r.json();
 if(d.erro){document.getElementById('resultado').innerHTML='<p>⚠️ '+esc(d.erro)+'</p>';return}
 mostrar(d);
};
</script></body></html>
"##;
