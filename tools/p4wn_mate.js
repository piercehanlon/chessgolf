// Runs p4wn 5k's own script without a page, plays the recorded moves into its board, and asks it after the last one.
const fs=require('fs'),vm=require('vm');
const html=fs.readFileSync(process.argv[2],'latin1'), code=html.match(/<script>([\s\S]*?)<\/script>/i)[1];
const moves=fs.readFileSync(process.argv[3],'utf8').split('\n').filter(l=>l.includes(' > position ')).pop().trim().split('moves ')[1].split(' ');
const images=new Proxy({},{get:()=>({})});
const c={document:{images,write(){},FF:{h:{selectedIndex:0}}},Math,parseInt,Function,Array}; vm.createContext(c); vm.runInContext(code,c); c.H();
const sq=t=>21+(t.charCodeAt(0)-97)+10*(t.charCodeAt(1)-49), nm=n=>String.fromCharCode(97+n%10-1)+(Math.floor(n/10)-1);
moves.forEach((m,i)=>{ const b=m[4]?{q:0,b:1,n:2,r:3}[m[4]]:0; const ok=vm.runInContext(`mv(${sq(m)},${sq(m.slice(2))},${b})`,c); if(!ok||c.J) console.log('half-move',i+1,m,'accepted',ok,'J',c.J); });
const L='.PRNBQK?.prnbqk'; for(let r=9;r>1;r--) console.log([...Array(8)].map((_,f)=>{const v=c.R[r*10+f+1];return v?(L[v]||v):'.'}).join(' '));
for(let k=0;k<3;k++){ const t=vm.runInContext('Z(2,M,0,BE,BE,Al,Bt,K)',c); console.log('side',c.M,'game over flag',c.J,'its answer',nm(t[1])+nm(t[2]),'score',t[0]); }
