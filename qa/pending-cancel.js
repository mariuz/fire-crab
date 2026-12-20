// qa/pending-cancel.js <port> <database>: cancels that arrive while nothing
// runs, then what the next calls answer. Prints one line a case.
const path = require('path');
const Firebird = require(require.resolve('node-firebird', { paths: [process.env.NODE_PATH || '', path.join(process.env.HOME, '.local/share/fire-crab-qa/node_modules'), process.cwd()].filter(Boolean) }));
const [port, database] = process.argv.slice(2);
const opt = { host: '127.0.0.1', port: +port, database, user: process.env.ISC_USER || 'SYSDBA', password: process.env.ISC_PASSWORD || 'masterkey' };
const DISABLE = 1, ENABLE = 2, RAISE = 3;
const attach = () => new Promise((ok, no) => Firebird.attach(opt, (e, d) => e ? no(e) : ok(d)));
// (a query leaves a deferred op_free_statement in the client's buffer, which
// travels in one write with the cancel and may be the call that takes it: so
// the cancels are sent after an attach or the start of a transaction, when
// nothing is deferred)
const done = (ok, e, r) => ok(e ? 'ERR ' + (e.gdscode || e.message) : r ? 'rows ' + r.length : 'ok');
const query = (on) => new Promise(ok => on.query('select 1 as n from rdb$database', [], (e, r) => done(ok, e, r)));
const begin = (db) => new Promise((ok, no) => db.transaction(Firebird.ISOLATION_READ_COMMITTED, (e, t) => e ? no(e) : ok(t)));
const end = (t, how) => new Promise(ok => t[how](e => done(ok, e)));
const pause = ms => new Promise(ok => setTimeout(ok, ms));
const cases = {
    'a raise, then two queries': [RAISE],
    'two raises': [RAISE, RAISE],
    'a raise, then disable': [RAISE, DISABLE],
    'a raise, disable and enable': [RAISE, DISABLE, ENABLE],
    'a raise while disabled': [DISABLE, RAISE],
    'a raise while disabled, then enable': [DISABLE, RAISE, ENABLE],
    'disable, enable, a raise': [DISABLE, ENABLE, RAISE],
    'no cancel': [],
};
(async () => {
    setTimeout(() => { console.log('TIMEOUT'); process.exit(2); }, 40000).unref();
    for (const [label, kinds] of Object.entries(cases)) {
        for (const at of ['attach', 'transaction', 'commit', 'rollback']) {
            const db = await attach();
            const tx = at === 'attach' ? null : await begin(db);
            for (const k of kinds) { db.connection.cancelOperation(k); await pause(60); }
            const out = [];
            if (at === 'commit' || at === 'rollback') out.push(at + ' ' + await end(tx, at));
            const on = at === 'transaction' ? tx : db;
            out.push(await query(on), await query(on));
            console.log(label + ', after the ' + (at === 'attach' ? at : 'start of a transaction') + ': ' + out.join(', '));
            if (at === 'transaction') await end(tx, 'rollback');
            db.detach(() => {});
            await pause(40);
        }
    }
    process.exit(0);
})().catch(e => { console.log('FAILED ' + e.message); process.exit(1); });
