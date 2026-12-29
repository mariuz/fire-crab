#!/bin/bash
# HANDLERS OF ONE ERROR on the compiled route: `WHEN GDSCODE`, `SQLCODE`,
# `SQLSTATE`, `EXCEPTION` and `ANY`, each against sixteen kinds of error
# raised in a procedure it calls; what GDSCODE, SQLCODE and SQLSTATE read in
# the handler, after it and in a routine called from it; which of several
# conditions and handlers is taken; what the handled statement undid.
#
# Usage: qa/serve-real-whencode.sh [port]   (default 4912)
set -u
FCWIRE="${FCWIRE:-$(dirname "$0")/../target/release/fcwire}"
ISQL="${ISQL:-isql}"
PORT="${1:-4912}"
U="${ISC_USER:-SYSDBA}"; P="${ISC_PASSWORD:-masterkey}"
D="/tmp/fbhandson"
FC_SRV_TRACE=1 "$FCWIRE" serve "127.0.0.1:$PORT" "$U" "$P" >/tmp/fc-serve-whencode.log 2>&1 &
srv=$!
trap 'kill $srv 2>/dev/null; rm -f "$D"/whencode-*.fdb' EXIT
i=0; while [ $i -lt 20 ]; do
    kill -0 $srv 2>/dev/null || break
    ( exec 3<>"/dev/tcp/127.0.0.1/$PORT" ) 2>/dev/null && break
    i=$((i + 1)); sleep 0.1
done
kill -0 $srv 2>/dev/null || { echo "FAIL fcwire is not running - port $PORT already in use?"; exit 1; }
fail=0
run() { # <port> <file>  (script on stdin)
    rm -f "$2"
    echo "create database '127.0.0.1/$1:$2' user '$U' password '$P' default character set utf8;" | "$ISQL" -q || return
    "$ISQL" -q -ch utf8 -user "$U" -pas "$P" "127.0.0.1/$1:$2" 2>&1 | sed 's/[[:space:]]*$//' | grep -vE '^[A-Z$_]+ +[0-9a-f]+:[0-9a-f]+$' # (blob ids)
}
same() { # <label> <least lines>  (script on stdin)
    local sql a b
    sql=$(cat)
    a=$(run 3050 "$D/whencode-eng.fdb" <<< "$sql")
    b=$(run "$PORT" "$D/whencode-fc.fdb" <<< "$sql")
    if [ "$(printf '%s\n' "$a" | wc -l)" -lt "$2" ]; then echo "FAIL $1: the engine answered too little"; printf '%s\n' "$a" | head -5 | sed 's/^/     /'; fail=1
    elif [ "$a" = "$b" ]; then echo "OK   $1 [$(printf '%s\n' "$a" | wc -l) lines]"
    else echo "DIFF $1"; diff <(printf '%s\n' "$a") <(printf '%s\n' "$b") | head -12 | sed 's/^/     /'; fail=1; fi
}




tables="create table t(id int not null primary key, a int, sm smallint); create table c(id int, t int references t); create table nd(a int); create unique index nd_u on nd(a); create table ck(a int check (a > 0)); create exception ex 'the one'; commit; insert into t(id, a) values (1, 1); insert into t(id, a) values (2, 1); insert into c values (1, 1); insert into nd values (1); commit;"
same "25 conditions against 16 errors" 1000 <<SQL
$tables
$(cat <<'BODY'
set term ^;
create procedure bang(k int) returns (z int) as declare x0 int = 0; declare s varchar(5); declare sm smallint; declare b bigint; begin
  if (k = 1) then z = 1 / x0;
  if (k = 2) then insert into t(id, a) values (1, 1);
  if (k = 3) then insert into c values (1, 77);
  if (k = 4) then insert into t(id, a) values (null, 1);
  if (k = 5) then z = cast('q' || x0 as int);
  if (k = 6) then exception ex;
  if (k = 7) then s = 'abcdefgh' || x0;
  if (k = 8) then sm = 40000 + x0;
  if (k = 9) then insert into nd values (1);
  if (k = 10) then delete from t where id = 1;
  if (k = 11) then insert into t(id, sm) values (50, 99999 + :x0);
  if (k = 12) then insert into ck values (-1);
  if (k = 13) then exception ex 'mine';
  if (k = 14) then select id from t into z;
  if (k = 15) then b = 9223372036854775807 + 1 + x0;
  if (k = 16) then update t set id = 2 where id = 1;
  z = 0;
end^
create procedure w0(k int) returns (r varchar(30), g int, q int, s varchar(9)) as declare z int; begin r = 'nothing'; begin execute procedure bang(k) returning_values z; when gdscode arith_except do begin r = 'caught'; g = gdscode; q = sqlcode; s = sqlstate; end end r = r || ' ' || gdscode || ' ' || sqlcode || ' ' || sqlstate; end^
create procedure w1(k int) returns (r varchar(30), g int, q int, s varchar(9)) as declare z int; begin r = 'nothing'; begin execute procedure bang(k) returning_values z; when gdscode exception_integer_divide_by_zero do begin r = 'caught'; g = gdscode; q = sqlcode; s = sqlstate; end end r = r || ' ' || gdscode || ' ' || sqlcode || ' ' || sqlstate; end^
create procedure w2(k int) returns (r varchar(30), g int, q int, s varchar(9)) as declare z int; begin r = 'nothing'; begin execute procedure bang(k) returning_values z; when gdscode unique_key_violation do begin r = 'caught'; g = gdscode; q = sqlcode; s = sqlstate; end end r = r || ' ' || gdscode || ' ' || sqlcode || ' ' || sqlstate; end^
create procedure w3(k int) returns (r varchar(30), g int, q int, s varchar(9)) as declare z int; begin r = 'nothing'; begin execute procedure bang(k) returning_values z; when gdscode foreign_key do begin r = 'caught'; g = gdscode; q = sqlcode; s = sqlstate; end end r = r || ' ' || gdscode || ' ' || sqlcode || ' ' || sqlstate; end^
create procedure w4(k int) returns (r varchar(30), g int, q int, s varchar(9)) as declare z int; begin r = 'nothing'; begin execute procedure bang(k) returning_values z; when gdscode not_valid do begin r = 'caught'; g = gdscode; q = sqlcode; s = sqlstate; end end r = r || ' ' || gdscode || ' ' || sqlcode || ' ' || sqlstate; end^
create procedure w5(k int) returns (r varchar(30), g int, q int, s varchar(9)) as declare z int; begin r = 'nothing'; begin execute procedure bang(k) returning_values z; when gdscode convert_error do begin r = 'caught'; g = gdscode; q = sqlcode; s = sqlstate; end end r = r || ' ' || gdscode || ' ' || sqlcode || ' ' || sqlstate; end^
create procedure w6(k int) returns (r varchar(30), g int, q int, s varchar(9)) as declare z int; begin r = 'nothing'; begin execute procedure bang(k) returning_values z; when gdscode except do begin r = 'caught'; g = gdscode; q = sqlcode; s = sqlstate; end end r = r || ' ' || gdscode || ' ' || sqlcode || ' ' || sqlstate; end^
create procedure w7(k int) returns (r varchar(30), g int, q int, s varchar(9)) as declare z int; begin r = 'nothing'; begin execute procedure bang(k) returning_values z; when gdscode no_dup do begin r = 'caught'; g = gdscode; q = sqlcode; s = sqlstate; end end r = r || ' ' || gdscode || ' ' || sqlcode || ' ' || sqlstate; end^
create procedure w8(k int) returns (r varchar(30), g int, q int, s varchar(9)) as declare z int; begin r = 'nothing'; begin execute procedure bang(k) returning_values z; when gdscode string_truncation do begin r = 'caught'; g = gdscode; q = sqlcode; s = sqlstate; end end r = r || ' ' || gdscode || ' ' || sqlcode || ' ' || sqlstate; end^
create procedure w9(k int) returns (r varchar(30), g int, q int, s varchar(9)) as declare z int; begin r = 'nothing'; begin execute procedure bang(k) returning_values z; when sqlcode -802 do begin r = 'caught'; g = gdscode; q = sqlcode; s = sqlstate; end end r = r || ' ' || gdscode || ' ' || sqlcode || ' ' || sqlstate; end^
create procedure w10(k int) returns (r varchar(30), g int, q int, s varchar(9)) as declare z int; begin r = 'nothing'; begin execute procedure bang(k) returning_values z; when sqlcode -803 do begin r = 'caught'; g = gdscode; q = sqlcode; s = sqlstate; end end r = r || ' ' || gdscode || ' ' || sqlcode || ' ' || sqlstate; end^
create procedure w11(k int) returns (r varchar(30), g int, q int, s varchar(9)) as declare z int; begin r = 'nothing'; begin execute procedure bang(k) returning_values z; when sqlcode -530 do begin r = 'caught'; g = gdscode; q = sqlcode; s = sqlstate; end end r = r || ' ' || gdscode || ' ' || sqlcode || ' ' || sqlstate; end^
create procedure w12(k int) returns (r varchar(30), g int, q int, s varchar(9)) as declare z int; begin r = 'nothing'; begin execute procedure bang(k) returning_values z; when sqlcode -413 do begin r = 'caught'; g = gdscode; q = sqlcode; s = sqlstate; end end r = r || ' ' || gdscode || ' ' || sqlcode || ' ' || sqlstate; end^
create procedure w13(k int) returns (r varchar(30), g int, q int, s varchar(9)) as declare z int; begin r = 'nothing'; begin execute procedure bang(k) returning_values z; when sqlcode -836 do begin r = 'caught'; g = gdscode; q = sqlcode; s = sqlstate; end end r = r || ' ' || gdscode || ' ' || sqlcode || ' ' || sqlstate; end^
create procedure w14(k int) returns (r varchar(30), g int, q int, s varchar(9)) as declare z int; begin r = 'nothing'; begin execute procedure bang(k) returning_values z; when sqlcode -625 do begin r = 'caught'; g = gdscode; q = sqlcode; s = sqlstate; end end r = r || ' ' || gdscode || ' ' || sqlcode || ' ' || sqlstate; end^
create procedure w15(k int) returns (r varchar(30), g int, q int, s varchar(9)) as declare z int; begin r = 'nothing'; begin execute procedure bang(k) returning_values z; when sqlstate '22012' do begin r = 'caught'; g = gdscode; q = sqlcode; s = sqlstate; end end r = r || ' ' || gdscode || ' ' || sqlcode || ' ' || sqlstate; end^
create procedure w16(k int) returns (r varchar(30), g int, q int, s varchar(9)) as declare z int; begin r = 'nothing'; begin execute procedure bang(k) returning_values z; when sqlstate '22000' do begin r = 'caught'; g = gdscode; q = sqlcode; s = sqlstate; end end r = r || ' ' || gdscode || ' ' || sqlcode || ' ' || sqlstate; end^
create procedure w17(k int) returns (r varchar(30), g int, q int, s varchar(9)) as declare z int; begin r = 'nothing'; begin execute procedure bang(k) returning_values z; when sqlstate '23000' do begin r = 'caught'; g = gdscode; q = sqlcode; s = sqlstate; end end r = r || ' ' || gdscode || ' ' || sqlcode || ' ' || sqlstate; end^
create procedure w18(k int) returns (r varchar(30), g int, q int, s varchar(9)) as declare z int; begin r = 'nothing'; begin execute procedure bang(k) returning_values z; when sqlstate '22018' do begin r = 'caught'; g = gdscode; q = sqlcode; s = sqlstate; end end r = r || ' ' || gdscode || ' ' || sqlcode || ' ' || sqlstate; end^
create procedure w19(k int) returns (r varchar(30), g int, q int, s varchar(9)) as declare z int; begin r = 'nothing'; begin execute procedure bang(k) returning_values z; when sqlstate 'HY000' do begin r = 'caught'; g = gdscode; q = sqlcode; s = sqlstate; end end r = r || ' ' || gdscode || ' ' || sqlcode || ' ' || sqlstate; end^
create procedure w20(k int) returns (r varchar(30), g int, q int, s varchar(9)) as declare z int; begin r = 'nothing'; begin execute procedure bang(k) returning_values z; when sqlstate '22003' do begin r = 'caught'; g = gdscode; q = sqlcode; s = sqlstate; end end r = r || ' ' || gdscode || ' ' || sqlcode || ' ' || sqlstate; end^
create procedure w21(k int) returns (r varchar(30), g int, q int, s varchar(9)) as declare z int; begin r = 'nothing'; begin execute procedure bang(k) returning_values z; when sqlstate '22001' do begin r = 'caught'; g = gdscode; q = sqlcode; s = sqlstate; end end r = r || ' ' || gdscode || ' ' || sqlcode || ' ' || sqlstate; end^
create procedure w22(k int) returns (r varchar(30), g int, q int, s varchar(9)) as declare z int; begin r = 'nothing'; begin execute procedure bang(k) returning_values z; when sqlstate '42000' do begin r = 'caught'; g = gdscode; q = sqlcode; s = sqlstate; end end r = r || ' ' || gdscode || ' ' || sqlcode || ' ' || sqlstate; end^
create procedure w23(k int) returns (r varchar(30), g int, q int, s varchar(9)) as declare z int; begin r = 'nothing'; begin execute procedure bang(k) returning_values z; when exception ex do begin r = 'caught'; g = gdscode; q = sqlcode; s = sqlstate; end end r = r || ' ' || gdscode || ' ' || sqlcode || ' ' || sqlstate; end^
create procedure w24(k int) returns (r varchar(30), g int, q int, s varchar(9)) as declare z int; begin r = 'nothing'; begin execute procedure bang(k) returning_values z; when any do begin r = 'caught'; g = gdscode; q = sqlcode; s = sqlstate; end end r = r || ' ' || gdscode || ' ' || sqlcode || ' ' || sqlstate; end^
set term ;^
commit;
execute procedure w0(1);
execute procedure w0(2);
execute procedure w0(3);
execute procedure w0(4);
execute procedure w0(5);
execute procedure w0(6);
execute procedure w0(7);
execute procedure w0(8);
execute procedure w0(9);
execute procedure w0(10);
execute procedure w0(11);
execute procedure w0(12);
execute procedure w0(13);
execute procedure w0(14);
execute procedure w0(15);
execute procedure w0(16);
execute procedure w1(1);
execute procedure w1(2);
execute procedure w1(3);
execute procedure w1(4);
execute procedure w1(5);
execute procedure w1(6);
execute procedure w1(7);
execute procedure w1(8);
execute procedure w1(9);
execute procedure w1(10);
execute procedure w1(11);
execute procedure w1(12);
execute procedure w1(13);
execute procedure w1(14);
execute procedure w1(15);
execute procedure w1(16);
execute procedure w2(1);
execute procedure w2(2);
execute procedure w2(3);
execute procedure w2(4);
execute procedure w2(5);
execute procedure w2(6);
execute procedure w2(7);
execute procedure w2(8);
execute procedure w2(9);
execute procedure w2(10);
execute procedure w2(11);
execute procedure w2(12);
execute procedure w2(13);
execute procedure w2(14);
execute procedure w2(15);
execute procedure w2(16);
execute procedure w3(1);
execute procedure w3(2);
execute procedure w3(3);
execute procedure w3(4);
execute procedure w3(5);
execute procedure w3(6);
execute procedure w3(7);
execute procedure w3(8);
execute procedure w3(9);
execute procedure w3(10);
execute procedure w3(11);
execute procedure w3(12);
execute procedure w3(13);
execute procedure w3(14);
execute procedure w3(15);
execute procedure w3(16);
execute procedure w4(1);
execute procedure w4(2);
execute procedure w4(3);
execute procedure w4(4);
execute procedure w4(5);
execute procedure w4(6);
execute procedure w4(7);
execute procedure w4(8);
execute procedure w4(9);
execute procedure w4(10);
execute procedure w4(11);
execute procedure w4(12);
execute procedure w4(13);
execute procedure w4(14);
execute procedure w4(15);
execute procedure w4(16);
execute procedure w5(1);
execute procedure w5(2);
execute procedure w5(3);
execute procedure w5(4);
execute procedure w5(5);
execute procedure w5(6);
execute procedure w5(7);
execute procedure w5(8);
execute procedure w5(9);
execute procedure w5(10);
execute procedure w5(11);
execute procedure w5(12);
execute procedure w5(13);
execute procedure w5(14);
execute procedure w5(15);
execute procedure w5(16);
execute procedure w6(1);
execute procedure w6(2);
execute procedure w6(3);
execute procedure w6(4);
execute procedure w6(5);
execute procedure w6(6);
execute procedure w6(7);
execute procedure w6(8);
execute procedure w6(9);
execute procedure w6(10);
execute procedure w6(11);
execute procedure w6(12);
execute procedure w6(13);
execute procedure w6(14);
execute procedure w6(15);
execute procedure w6(16);
execute procedure w7(1);
execute procedure w7(2);
execute procedure w7(3);
execute procedure w7(4);
execute procedure w7(5);
execute procedure w7(6);
execute procedure w7(7);
execute procedure w7(8);
execute procedure w7(9);
execute procedure w7(10);
execute procedure w7(11);
execute procedure w7(12);
execute procedure w7(13);
execute procedure w7(14);
execute procedure w7(15);
execute procedure w7(16);
execute procedure w8(1);
execute procedure w8(2);
execute procedure w8(3);
execute procedure w8(4);
execute procedure w8(5);
execute procedure w8(6);
execute procedure w8(7);
execute procedure w8(8);
execute procedure w8(9);
execute procedure w8(10);
execute procedure w8(11);
execute procedure w8(12);
execute procedure w8(13);
execute procedure w8(14);
execute procedure w8(15);
execute procedure w8(16);
execute procedure w9(1);
execute procedure w9(2);
execute procedure w9(3);
execute procedure w9(4);
execute procedure w9(5);
execute procedure w9(6);
execute procedure w9(7);
execute procedure w9(8);
execute procedure w9(9);
execute procedure w9(10);
execute procedure w9(11);
execute procedure w9(12);
execute procedure w9(13);
execute procedure w9(14);
execute procedure w9(15);
execute procedure w9(16);
execute procedure w10(1);
execute procedure w10(2);
execute procedure w10(3);
execute procedure w10(4);
execute procedure w10(5);
execute procedure w10(6);
execute procedure w10(7);
execute procedure w10(8);
execute procedure w10(9);
execute procedure w10(10);
execute procedure w10(11);
execute procedure w10(12);
execute procedure w10(13);
execute procedure w10(14);
execute procedure w10(15);
execute procedure w10(16);
execute procedure w11(1);
execute procedure w11(2);
execute procedure w11(3);
execute procedure w11(4);
execute procedure w11(5);
execute procedure w11(6);
execute procedure w11(7);
execute procedure w11(8);
execute procedure w11(9);
execute procedure w11(10);
execute procedure w11(11);
execute procedure w11(12);
execute procedure w11(13);
execute procedure w11(14);
execute procedure w11(15);
execute procedure w11(16);
execute procedure w12(1);
execute procedure w12(2);
execute procedure w12(3);
execute procedure w12(4);
execute procedure w12(5);
execute procedure w12(6);
execute procedure w12(7);
execute procedure w12(8);
execute procedure w12(9);
execute procedure w12(10);
execute procedure w12(11);
execute procedure w12(12);
execute procedure w12(13);
execute procedure w12(14);
execute procedure w12(15);
execute procedure w12(16);
execute procedure w13(1);
execute procedure w13(2);
execute procedure w13(3);
execute procedure w13(4);
execute procedure w13(5);
execute procedure w13(6);
execute procedure w13(7);
execute procedure w13(8);
execute procedure w13(9);
execute procedure w13(10);
execute procedure w13(11);
execute procedure w13(12);
execute procedure w13(13);
execute procedure w13(14);
execute procedure w13(15);
execute procedure w13(16);
execute procedure w14(1);
execute procedure w14(2);
execute procedure w14(3);
execute procedure w14(4);
execute procedure w14(5);
execute procedure w14(6);
execute procedure w14(7);
execute procedure w14(8);
execute procedure w14(9);
execute procedure w14(10);
execute procedure w14(11);
execute procedure w14(12);
execute procedure w14(13);
execute procedure w14(14);
execute procedure w14(15);
execute procedure w14(16);
execute procedure w15(1);
execute procedure w15(2);
execute procedure w15(3);
execute procedure w15(4);
execute procedure w15(5);
execute procedure w15(6);
execute procedure w15(7);
execute procedure w15(8);
execute procedure w15(9);
execute procedure w15(10);
execute procedure w15(11);
execute procedure w15(12);
execute procedure w15(13);
execute procedure w15(14);
execute procedure w15(15);
execute procedure w15(16);
execute procedure w16(1);
execute procedure w16(2);
execute procedure w16(3);
execute procedure w16(4);
execute procedure w16(5);
execute procedure w16(6);
execute procedure w16(7);
execute procedure w16(8);
execute procedure w16(9);
execute procedure w16(10);
execute procedure w16(11);
execute procedure w16(12);
execute procedure w16(13);
execute procedure w16(14);
execute procedure w16(15);
execute procedure w16(16);
execute procedure w17(1);
execute procedure w17(2);
execute procedure w17(3);
execute procedure w17(4);
execute procedure w17(5);
execute procedure w17(6);
execute procedure w17(7);
execute procedure w17(8);
execute procedure w17(9);
execute procedure w17(10);
execute procedure w17(11);
execute procedure w17(12);
execute procedure w17(13);
execute procedure w17(14);
execute procedure w17(15);
execute procedure w17(16);
execute procedure w18(1);
execute procedure w18(2);
execute procedure w18(3);
execute procedure w18(4);
execute procedure w18(5);
execute procedure w18(6);
execute procedure w18(7);
execute procedure w18(8);
execute procedure w18(9);
execute procedure w18(10);
execute procedure w18(11);
execute procedure w18(12);
execute procedure w18(13);
execute procedure w18(14);
execute procedure w18(15);
execute procedure w18(16);
execute procedure w19(1);
execute procedure w19(2);
execute procedure w19(3);
execute procedure w19(4);
execute procedure w19(5);
execute procedure w19(6);
execute procedure w19(7);
execute procedure w19(8);
execute procedure w19(9);
execute procedure w19(10);
execute procedure w19(11);
execute procedure w19(12);
execute procedure w19(13);
execute procedure w19(14);
execute procedure w19(15);
execute procedure w19(16);
execute procedure w20(1);
execute procedure w20(2);
execute procedure w20(3);
execute procedure w20(4);
execute procedure w20(5);
execute procedure w20(6);
execute procedure w20(7);
execute procedure w20(8);
execute procedure w20(9);
execute procedure w20(10);
execute procedure w20(11);
execute procedure w20(12);
execute procedure w20(13);
execute procedure w20(14);
execute procedure w20(15);
execute procedure w20(16);
execute procedure w21(1);
execute procedure w21(2);
execute procedure w21(3);
execute procedure w21(4);
execute procedure w21(5);
execute procedure w21(6);
execute procedure w21(7);
execute procedure w21(8);
execute procedure w21(9);
execute procedure w21(10);
execute procedure w21(11);
execute procedure w21(12);
execute procedure w21(13);
execute procedure w21(14);
execute procedure w21(15);
execute procedure w21(16);
execute procedure w22(1);
execute procedure w22(2);
execute procedure w22(3);
execute procedure w22(4);
execute procedure w22(5);
execute procedure w22(6);
execute procedure w22(7);
execute procedure w22(8);
execute procedure w22(9);
execute procedure w22(10);
execute procedure w22(11);
execute procedure w22(12);
execute procedure w22(13);
execute procedure w22(14);
execute procedure w22(15);
execute procedure w22(16);
execute procedure w23(1);
execute procedure w23(2);
execute procedure w23(3);
execute procedure w23(4);
execute procedure w23(5);
execute procedure w23(6);
execute procedure w23(7);
execute procedure w23(8);
execute procedure w23(9);
execute procedure w23(10);
execute procedure w23(11);
execute procedure w23(12);
execute procedure w23(13);
execute procedure w23(14);
execute procedure w23(15);
execute procedure w23(16);
execute procedure w24(1);
execute procedure w24(2);
execute procedure w24(3);
execute procedure w24(4);
execute procedure w24(5);
execute procedure w24(6);
execute procedure w24(7);
execute procedure w24(8);
execute procedure w24(9);
execute procedure w24(10);
execute procedure w24(11);
execute procedure w24(12);
execute procedure w24(13);
execute procedure w24(14);
execute procedure w24(15);
execute procedure w24(16);
BODY
)
SQL
same "order, several conditions, nesting, what is undone" 60 <<SQL
$tables
$(cat <<'BODY'
create table lg(n int, w varchar(40)); commit;
set term ^;
create procedure seen returns (r varchar(40)) as begin r = gdscode || '/' || sqlcode || '/' || sqlstate; end^
create procedure o1(k int) returns (r varchar(90)) as declare z int; begin begin insert into lg values (:k, 'in'); if (k = 1) then z = 1 / (k - 1); if (k = 2) then insert into t(id) values (1); if (k = 3) then exception ex; if (k = 4) then z = 'a' || k;
 when gdscode unique_key_violation, sqlstate '22012' do r = 'two: ' || sqlstate; when sqlcode -836 do begin execute procedure seen returning_values r; r = r || ' here ' || gdscode; end when any do r = 'any ' || sqlcode; end end^
create procedure o2(k int) returns (r varchar(200)) as declare z int; begin r = ''; begin begin z = 1 / (k - k); when sqlcode -803 do r = r || 'wrong'; end when gdscode arith_except do begin r = r || sqlcode; begin insert into t(id) values (1); when sqlstate '23000' do r = r || ' then ' || sqlcode; end r = r || ' after ' || sqlcode || ' ' || sqlstate; end end end^
create procedure o3 returns (n int, s int) as declare i int = 0; begin n = 0; while (i < 5) do begin begin insert into lg values (:i, 'loop'); insert into t(id) values (:i); s = coalesce(s, 0) + row_count; when gdscode unique_key_violation do n = n + 1; end i = i + 1; end end^
create procedure o4(k int) as begin insert into lg values (:k, 'o4'); insert into t(id) values (1); when gdscode unique_key_violation do begin insert into lg values (gdscode, sqlstate); exception; end end^
create procedure o5(k int) as begin insert into t(id) values (1); when gdscode foreign_key do insert into lg values (1, 'no'); end^
create procedure o6(k int) returns (r varchar(20)) as declare z int; begin for select id from t order by id into z do begin r = 'row ' || z; if (z = 2) then z = 1 / (k - k); suspend; when sqlstate '22012' do begin r = 'state ' || sqlstate; suspend; end end end^
set term ;^
commit;
execute procedure o1(1); execute procedure o1(2); execute procedure o1(3); execute procedure o1(4); execute procedure o2(1); execute procedure o3; select * from lg order by n, w; select id from t; commit;
execute procedure o4(9); select count(*) from lg; execute procedure o5(1); select * from o6(1); execute procedure seen;
set term ^;
execute block returns (r varchar(60)) as declare z int = 0; begin begin z = 1 / z; when sqlcode -802 do r = gdscode || ' ' || sqlstate; end suspend; insert into t(id) values (1); when gdscode unique_key_violation do begin r = 'dup ' || sqlcode; suspend; end end^
execute block as begin insert into t(id) values (1); when gdscode foreign_key do begin end end^
set term ;^
BODY
)
SQL
# (past 200 keys asked of an index the request counts them all, and keeps the
# count through what is undone)
same "keys counted through 3,000 undone writes" 20 <<'SQL'
create table p(id int not null primary key, u int unique, w varchar(10)); create table k(id int not null primary key, p int references p on delete cascade, q int); create unique descending index k_q on k(q); create exception ex 'x'; commit;
insert into p select n, n * 10, 'p' || n from generate_series(1, 300) as g(n); insert into k select n, n, n from generate_series(1, 300) as g(n); commit;
set term ^;
create procedure mix(n int) returns (ok int, dup int, fk int, xx int, h bigint) as declare i int = 0; declare a int; declare b int; begin
  ok = 0; dup = 0; fk = 0; xx = 0; h = 0;
  while (i < n) do begin
    a = mod(i * 7919, 641); b = mod(i * 104729, 587);
    begin
      if (mod(i, 6) = 0) then insert into p values (:a, :b, 'n');
      if (mod(i, 6) = 1) then update p set id = :a, u = :b where id = :b;
      if (mod(i, 6) = 2) then insert into k values (:a, :b, :i);
      if (mod(i, 6) = 3) then begin insert into p values (:a + 1000, :b + 10000, 'z'); update p set u = :b where id = :a + 1000; update k set q = :a where id = :b; end
      if (mod(i, 6) = 4) then begin delete from k where id = :a; insert into k values (:a, null, :b); if (mod(i, 5) = 0) then exception ex; end
      if (mod(i, 6) = 5) then begin update k set q = q + 1 where id between :a and :a + 3; if (mod(i, 7) = 0) then begin delete from k where p = :b; delete from p where id = :b; end if (mod(i, 11) = 0) then exception ex; end
      ok = ok + 1;
    when gdscode unique_key_violation, gdscode no_dup do begin dup = dup + 1; h = mod(h * 31 + i, 1000003); end
    when gdscode foreign_key do begin fk = fk + 1; h = mod(h * 37 + i, 1000003); end
    when exception ex do xx = xx + 1;
    end
    i = i + 1;
  end
end^
set term ;^
commit;
execute procedure mix(3000);
select count(*), sum(id), sum(u) from p; select count(*), sum(id), sum(p), sum(q) from k; select count(*) from p where u is not null and id > 500; commit;
execute procedure mix(1500); select count(*), sum(id), sum(u) from p; select count(*), sum(id), sum(p), sum(q) from k; rollback;
select count(*), sum(id), sum(u) from p;
SQL
chmod 666 "$D/whencode-fc.fdb"; said=$(gfix -v -full -user "$U" -pas "$P" "127.0.0.1/3050:$D/whencode-fc.fdb" 2>&1); [ -z "$said" ] && echo "OK   the engine finds no error in the file" || { echo "FAIL gfix: $said"; fail=1; }
n=$(grep -c 'exe_proc_write served' /tmp/fc-serve-whencode.log); [ "$n" -ge 50 ] && echo "OK   the compiled route served them [$n]" || { echo "FAIL the compiled route served only $n"; fail=1; }
[ $fail = 0 ] && echo "PASS" || echo "FAIL"
exit $fail
