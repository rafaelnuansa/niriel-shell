// light/dark: the visitor's choice wins, otherwise the system setting; runs in <head> so the page never flashes
(function(){var r=document.documentElement,k='niriel-theme',m=matchMedia('(prefers-color-scheme: light)');
function set(t,save){r.dataset.theme=t;if(save)try{localStorage.setItem(k,t)}catch(e){}var b=document.getElementById('theme');if(b){b.textContent=t==='light'?'\u263E':'\u2600';b.title=b.ariaLabel=t==='light'?'Switch to dark mode':'Switch to light mode'}}
var saved;try{saved=localStorage.getItem(k)}catch(e){}
set(saved||(m.matches?'light':'dark'));
addEventListener('DOMContentLoaded',function(){set(r.dataset.theme);document.getElementById('theme').onclick=function(){set(r.dataset.theme==='light'?'dark':'light',true)}});
m.addEventListener('change',function(e){var s;try{s=localStorage.getItem(k)}catch(x){}if(!s)set(e.matches?'light':'dark')})})();
