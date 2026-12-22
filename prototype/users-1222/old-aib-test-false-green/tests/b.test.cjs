const {test}=require('node:test');const a=require('node:assert');const {DatabaseSync:D}=require('node:sqlite');
test('x',()=>{a.equal(new D('a.db').prepare('select x from t').get().x,1)});
