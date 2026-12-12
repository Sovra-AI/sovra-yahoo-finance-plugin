import {readFileSync} from 'node:fs';
import {strict as assert} from 'node:assert';
import {test} from 'node:test';
const module = new WebAssembly.Module(readFileSync(process.env.SOVRA_TEST_WASM || 'plugin.wasm'));
function call(name,args) {
  const instance = new WebAssembly.Instance(module, {});
  const {memory,sovra_alloc,sovra_call}=instance.exports;
  const put = text => {const bytes=new TextEncoder().encode(text);const ptr=sovra_alloc(bytes.length);new Uint8Array(memory.buffer,ptr,bytes.length).set(bytes);return [ptr,bytes.length];};
  const n=put(name),a=put(JSON.stringify(args)),result=sovra_call(...n,...a);
  const ptr=Number(result>>32n),length=Number(result&0xffffffffn);
  assert.ok(length <= 262144);
  return JSON.parse(new TextDecoder().decode(new Uint8Array(memory.buffer,ptr,length)));
}
test('provider module has no imports or network access',()=>assert.deepEqual(WebAssembly.Module.imports(module),[]));
test('actual module reports unavailable without fabricated prices',()=>{
  const value=JSON.parse(call('market_history',{symbol:'AAPL',range:'1mo'}).text);
  assert.equal(value.status,'unavailable');assert.equal(value.reason,'provider_access_required');assert.deepEqual(value.bars,[]);
});
test('actual module imports historical prices and rejects corrupt data',()=>{
  const args={symbol:'TEST',currency:'USD',csv:'Date,Open,High,Low,Close,Adj Close,Volume\r\n2024-02-29,10,12,9,11,10.5,100\r\n'};
  const value=JSON.parse(call('import_yahoo_csv',args).text);
  assert.equal(value.status,'historical');assert.equal(value.bars[0].time,1709164800);assert.equal(value.bars[0].close,11);
  assert.match(call('import_yahoo_csv',{...args,csv:args.csv.replace(',12,9',',8,9')}).error,/inconsistent/);
  assert.match(call('market_history',{symbol:'../../private',range:'1mo'}).error,/symbol/);
  assert.match(call('unknown',{}).error,/no tool/);
});

test('full-year daily imports fit the budget and reject a 367th row',()=>{
 const rows=Array.from({length:367},(_,i)=>`${new Date(Date.UTC(2024,0,1)+i*86400000).toISOString().slice(0,10)},10,12,9,11,11,100`);
 const header='Date,Open,High,Low,Close,Adj Close,Volume\n';
 const args={symbol:'TEST',currency:'USD',csv:header+rows.slice(0,366).join('\n')};
 assert.equal(JSON.parse(call('import_yahoo_csv',args).text).bars.length,366);
 assert.match(call('import_yahoo_csv',{...args,csv:header+rows.join('\n')}).error,/366/);
});
