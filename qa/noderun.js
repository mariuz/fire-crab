// qa/noderun.js <port> <database> - ONE node-firebird attachment answering
// many cells, where a gate started a node process (60 ms) and attached
// (another 60-90) for every one.  Driven by qa/noderun.sh.
//
// A request is one line, fields separated by 0x1f, a newline inside a field
// written as 0x1e:      <op> 0x1f <sql> 0x1f <json params> [0x1f <read-back sql>]
// The answer is one line, its own newlines written as 0x1e.  The ops print
// EXACTLY what the per-cell snippets they replace printed:
//   q     db.query: "ERR" | "(none)" | rows joined by ';'
//   qtx   one transaction, the statement then a read-back, ROLLED BACK:
//         "dml=<ERR|rows> rb=<ERR|rows>"
//   qmsg  one transaction, rolled back: "ERR <message>" | "rows <rows>"
// and "CONN_ERR" whenever the connection died under the cell (a lost
// connection is a server panic, never a refusal) or the cell outlived
// NODERUN_TIMEOUT seconds.  After a CONN_ERR the attachment is thrown away
// and the next cell gets a new one, so one bad cell costs only itself.
const F = require("node-firebird");
const readline = require("readline");
const [port, database] = process.argv.slice(2);
const TIMEOUT = 1000 * Number(process.env.NODERUN_TIMEOUT || 20);
const lost = e => /was lost|ECONNRESET|EPIPE|Connection is closed|socket hang up/i.test(String((e && e.message) || e));
const fmt = r => (!r || !r.length) ? "(none)" : r.map(x => Object.values(x).join()).join(";");

let conn = null;      // the live attachment, or null
let cell = null;      // the cell being answered: {id, timer}
let seq = 0;
const queue = [];

function drop() {
  const c = conn; conn = null;
  if (!c) return;
  try { c.connection._socket.destroy(); } catch (_) { /* already gone */ }
}
function answer(id, line) {
  if (!cell || cell.id !== id) return;          // a late callback of a dead cell
  clearTimeout(cell.timer); cell = null;
  process.stdout.write(String(line).replace(/\r?\n/g, "\x1e") + "\n");
  next();
}
function dead(id) { drop(); answer(id, "CONN_ERR"); }
process.on("uncaughtException", () => { if (cell) dead(cell.id); else drop(); });

function withConn(id, use) {
  if (conn) return use(conn);
  F.attach({ host: "127.0.0.1", port: +port, database, user: process.env.ISC_USER || "SYSDBA",
             password: process.env.ISC_PASSWORD || "masterkey" }, (e, db) => {
    if (!cell || cell.id !== id) { if (db) { try { db.connection._socket.destroy(); } catch (_) {} } return; }
    if (e) return dead(id);
    conn = db;
    try { db.on("error", () => {}); } catch (_) { /* not an emitter in this version */ }
    use(db);
  });
}

const ops = {
  q(id, db, sql, params) {
    db.query(sql, params, (e, r) => {
      if (e) return lost(e) ? dead(id) : answer(id, "ERR");
      answer(id, (!r || !r.length) ? "(none)" : r.map(x => Object.values(x).join()).join(";"));
    });
  },
  qtx(id, db, sql, params, rb) {
    db.transaction(F.ISOLATION_READ_COMMITTED, (et, tr) => {
      if (et) return dead(id);
      tr.query(sql, params, (e2, r) => {
        if (e2 && lost(e2)) return dead(id);
        const dml = e2 ? "ERR" : fmt(r);
        tr.query(rb, [], (e3, r2) => {
          if (e3 && lost(e3)) return dead(id);
          const back = e3 ? "ERR" : fmt(r2);
          tr.rollback(() => answer(id, "dml=" + dml + " rb=" + back));
        });
      });
    });
  },
  qmsg(id, db, sql, params) {
    db.transaction(F.ISOLATION_READ_COMMITTED, (et, tr) => {
      if (et) return dead(id);
      tr.query(sql, params, (e2, r) => {
        const out = e2 ? ("ERR " + e2.message.replace(/\s+/g, " ").trim()) : ("rows " + fmt(r));
        tr.rollback(() => answer(id, out));
      });
    });
  },
};

function next() {
  if (cell || !queue.length) return;
  const line = queue.shift();
  const [op, sql, params, rb] = line.split("\x1f").map(f => f.replace(/\x1e/g, "\n"));
  const id = ++seq;
  cell = { id, timer: setTimeout(() => dead(id), TIMEOUT) };
  let parsed;
  try { parsed = JSON.parse(params || "[]"); } catch (_) { return dead(id); }
  if (!ops[op]) return answer(id, "CONN_ERR");
  withConn(id, db => { try { ops[op](id, db, sql, parsed, rb); } catch (_) { dead(id); } });
}

readline.createInterface({ input: process.stdin }).on("line", l => { queue.push(l); next(); })
  .on("close", () => { const wait = () => (cell || queue.length) ? setTimeout(wait, 20) : (drop(), process.exit(0)); wait(); });
