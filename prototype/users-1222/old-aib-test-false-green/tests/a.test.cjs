const {test}=require('node:test');const a=require('node:assert');
test('x',()=>{a.equal(require('../foo'),1)});
