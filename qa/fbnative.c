/* fbnative <srcconn> <conn> <dec34|dec16|int128[:scale]> <value> <sql with one ?>
 *
 * Bind the ONE parameter NATIVELY - as SQL_DEC34, SQL_DEC16 or SQL_INT128,
 * in that type's own message layout - where an older driver sent text. The
 * bytes come from the ENGINE (<srcconn>, always the reference): the value
 * text is CAST there to the type and fetched raw, so this rig carries no
 * decimal arithmetic of its own and both sides are handed the same bytes.
 * Prints every row's first column joined by ';' (a text or integer column,
 * read in its described type), "(none)" for no row, "OK" for a statement with
 * no output (committed), or "ERR | <status lines>". */
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <ibase.h>
#ifndef SQL_INT128
#define SQL_INT128 32752
#endif
#ifndef SQL_DEC16
#define SQL_DEC16 32760
#define SQL_DEC34 32762
#endif
static void report(ISC_STATUS*st){ const ISC_STATUS*p=st; char b[512]; printf("ERR"); while(fb_interpret(b,sizeof b,&p)) printf(" | %s", b); printf("\n"); }
static int attach(ISC_STATUS*st,const char*conn,isc_db_handle*db){
  char d[128]; short dl=0;
  d[dl++]=isc_dpb_version1;
  d[dl++]=isc_dpb_user_name; d[dl++]=6; memcpy(d+dl,"SYSDBA",6); dl+=6;
  d[dl++]=isc_dpb_password;  d[dl++]=9; memcpy(d+dl,"masterkey",9); dl+=9;
  return isc_attach_database(st,0,conn,db,dl,d)!=0;
}
int main(int c,char**v){
  if(c<6){printf("usage: fbnative <srcconn> <conn> <dec34|dec16|int128[:scale]> <value> <sql>\n");return 2;}
  ISC_STATUS st[40]; short type, len, scale=0; char cast[64];
  if(!strcmp(v[3],"dec34")){type=(short)SQL_DEC34;len=16;strcpy(cast,"DECFLOAT(34)");}
  else if(!strcmp(v[3],"dec16")){type=(short)SQL_DEC16;len=8;strcpy(cast,"DECFLOAT(16)");}
  else if(!strncmp(v[3],"int128",6)){type=(short)SQL_INT128;len=16; if(v[3][6]==':') scale=(short)atoi(v[3]+7); sprintf(cast,"NUMERIC(38,%d)",scale);}
  else {printf("(unknown kind %s)\n",v[3]);return 2;}
  /* 1. the value's bytes, from the reference engine */
  char bytes[16]; memset(bytes,0,sizeof bytes);
  { isc_db_handle db=0; isc_tr_handle tr=0; isc_stmt_handle s=0; char q[512]; short ind=0;
    if(attach(st,v[1],&db)){printf("SRC ");report(st);return 0;}
    isc_start_transaction(st,&tr,1,&db,0,NULL); isc_dsql_allocate_statement(st,&db,&s);
    XSQLDA* o=(XSQLDA*)malloc(XSQLDA_LENGTH(1)); o->version=SQLDA_VERSION1; o->sqln=1;
    snprintf(q,sizeof q,"SELECT CAST('%s' AS %s) FROM RDB$DATABASE",v[4],cast);
    if(isc_dsql_prepare(st,&tr,&s,0,q,3,o)){printf("SRC ");report(st);return 0;}
    o->sqlvar[0].sqltype=type+1; o->sqlvar[0].sqllen=len; o->sqlvar[0].sqldata=bytes; o->sqlvar[0].sqlind=&ind;
    if(isc_dsql_execute(st,&tr,&s,1,NULL)||isc_dsql_fetch(st,&s,1,o)){printf("SRC ");report(st);return 0;}
    isc_rollback_transaction(st,&tr); isc_detach_database(st,&db); }
  /* 2. the statement, the parameter bound in that type */
  isc_db_handle db=0; isc_tr_handle tr=0; isc_stmt_handle s=0; int ok=0;
  if(attach(st,v[2],&db)){report(st);return 0;}
  isc_start_transaction(st,&tr,1,&db,0,NULL); isc_dsql_allocate_statement(st,&db,&s);
  XSQLDA* out=(XSQLDA*)malloc(XSQLDA_LENGTH(1)); out->version=SQLDA_VERSION1; out->sqln=1; out->sqld=0;
  if(isc_dsql_prepare(st,&tr,&s,0,v[5],3,out)){report(st);goto done;}
  XSQLDA* in=(XSQLDA*)malloc(XSQLDA_LENGTH(1)); in->version=SQLDA_VERSION1; in->sqln=1;
  isc_dsql_describe_bind(st,&s,1,in);
  if(in->sqld!=1){printf("(expected 1 input param, got %d)\n",in->sqld);goto done;}
  short n=0;
  in->sqlvar[0].sqltype=type+1; in->sqlvar[0].sqllen=len; in->sqlvar[0].sqlscale=-scale;
  in->sqlvar[0].sqldata=bytes; in->sqlvar[0].sqlind=&n;
  if(isc_dsql_execute(st,&tr,&s,1,in)){report(st);goto done;}
  if(out->sqld==0){ printf("OK\n"); ok=1; goto done; }
  /* the column is read in the type it was DESCRIBED as - no output
     coercion, which is another law and another gate's */
  { struct { short l; char t[512]; } vy; ISC_INT64 x=0; short xi=0; int any=0; long fr;
    int ty=out->sqlvar[0].sqltype&~1;
    int text=(ty==SQL_VARYING||ty==SQL_TEXT);
    if(text){ out->sqlvar[0].sqltype=SQL_VARYING+1; if(out->sqlvar[0].sqllen>500) out->sqlvar[0].sqllen=500; out->sqlvar[0].sqldata=(char*)&vy; }
    else if(ty==SQL_SHORT||ty==SQL_LONG||ty==SQL_INT64){ out->sqlvar[0].sqltype=ty+1; out->sqlvar[0].sqldata=(char*)&x; }
    else { printf("(column 1 is sqltype %d: CAST it to VARCHAR or an integer)\n",ty); goto done; }
    out->sqlvar[0].sqlind=&xi;
    while((fr=isc_dsql_fetch(st,&s,1,out))==0){
      if(any) printf(";");
      if(xi<0) printf("<null>"); else if(text) printf("%.*s",vy.l,vy.t);
      else printf("%lld",(long long)(ty==SQL_SHORT?*(short*)&x:ty==SQL_LONG?*(ISC_LONG*)&x:x));
      any=1; }
    if(fr!=100){ if(any) printf(" "); report(st);} else printf("%s\n", any?"":"(none)"); }
done:
  if(ok) isc_commit_transaction(st,&tr); else isc_rollback_transaction(st,&tr);
  isc_detach_database(st,&db); return 0;
}
