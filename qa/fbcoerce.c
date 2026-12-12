/* fbcoerce <conn> <short|long|int64|double|float|varying|text>[:n] <sql>
 *
 * Fetch the first column of every row IN A TYPE THE CLIENT CHOOSES, not the
 * one the statement describes: the legacy XSQLDA coercion every isc_dsql
 * application may use (COUNT(*) read into a long, any column read as
 * VARCHAR). fbclient sends the chosen layout as the output-message BLR and
 * the server converts each row to it. [:n] is the scale of an exact type
 * (digits after the point) or the byte length of a text one (default 40).
 * Prints the values joined by ';' - an exact one as its raw integer, a
 * double as %.17g, a float as %.9g, a text one between brackets - then
 * "(none)" for no row, and "ERR | <status lines>" where the fetch fails. */
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <ibase.h>
static void report(ISC_STATUS*st){ const ISC_STATUS*p=st; char b[512]; printf("ERR"); while(fb_interpret(b,sizeof b,&p)) printf(" | %s", b); printf("\n"); }
int main(int c,char**v){
  if(c<4){printf("usage: fbcoerce <conn> <type[:n]> <sql>\n");return 2;}
  ISC_STATUS st[40]; isc_db_handle db=0; isc_tr_handle tr=0; isc_stmt_handle s=0; char d[128]; short dl=0;
  char kind[32]; int n=-1; { char*colon=strchr(v[2],':'); size_t kl=colon?(size_t)(colon-v[2]):strlen(v[2]); if(kl>31)kl=31; memcpy(kind,v[2],kl); kind[kl]=0; if(colon)n=atoi(colon+1); }
  d[dl++]=isc_dpb_version1;
  d[dl++]=isc_dpb_user_name; d[dl++]=6; memcpy(d+dl,"SYSDBA",6); dl+=6;
  d[dl++]=isc_dpb_password;  d[dl++]=9; memcpy(d+dl,"masterkey",9); dl+=9;
  if(isc_attach_database(st,0,v[1],&db,dl,d)){report(st);return 0;}
  isc_start_transaction(st,&tr,1,&db,0,NULL); isc_dsql_allocate_statement(st,&db,&s);
  XSQLDA* o=(XSQLDA*)malloc(XSQLDA_LENGTH(1)); o->version=SQLDA_VERSION1; o->sqln=1; o->sqld=0;
  if(isc_dsql_prepare(st,&tr,&s,0,v[3],3,o)){report(st);goto done;}
  if(o->sqld<1){printf("(no output column)\n");goto done;}
  { union { short h; ISC_LONG l; ISC_INT64 q; double f; float g; struct { short l; char t[1024]; } vy; char tx[1024]; } u; short ind=0; int any=0; long fr;
    XSQLVAR* x=&o->sqlvar[0]; memset(&u,0,sizeof u);
    if(!strcmp(kind,"short")){x->sqltype=SQL_SHORT+1;x->sqllen=2;x->sqlscale=(short)-(n<0?0:n);}
    else if(!strcmp(kind,"long")){x->sqltype=SQL_LONG+1;x->sqllen=4;x->sqlscale=(short)-(n<0?0:n);}
    else if(!strcmp(kind,"int64")){x->sqltype=SQL_INT64+1;x->sqllen=8;x->sqlscale=(short)-(n<0?0:n);}
    else if(!strcmp(kind,"double")){x->sqltype=SQL_DOUBLE+1;x->sqllen=8;x->sqlscale=0;}
    else if(!strcmp(kind,"float")){x->sqltype=SQL_FLOAT+1;x->sqllen=4;x->sqlscale=0;}
    else if(!strcmp(kind,"varying")){x->sqltype=SQL_VARYING+1;x->sqllen=(short)(n<0?40:n);x->sqlscale=0;x->sqlsubtype=0;}
    else if(!strcmp(kind,"text")){x->sqltype=SQL_TEXT+1;x->sqllen=(short)(n<0?40:n);x->sqlscale=0;x->sqlsubtype=0;}
    else {printf("(unknown type %s)\n",kind);goto done;}
    x->sqldata=(char*)&u; x->sqlind=&ind;
    if(isc_dsql_execute(st,&tr,&s,1,NULL)){report(st);goto done;}
    while((fr=isc_dsql_fetch(st,&s,1,o))==0){
      if(any) printf(";");
      if(ind<0) printf("<null>");
      else if(!strcmp(kind,"short")) printf("%d",u.h);
      else if(!strcmp(kind,"long")) printf("%d",(int)u.l);
      else if(!strcmp(kind,"int64")) printf("%lld",(long long)u.q);
      else if(!strcmp(kind,"double")) printf("%.17g",u.f);
      else if(!strcmp(kind,"float")) printf("%.9g",u.g);
      else if(!strcmp(kind,"varying")) printf("[%.*s]",u.vy.l,u.vy.t);
      else printf("[%.*s]",x->sqllen,u.tx);
      any=1; }
    if(fr!=100){ if(any) printf(" "); report(st);} else printf("%s\n", any?"":"(none)"); }
done:
  isc_rollback_transaction(st,&tr); isc_detach_database(st,&db); return 0;
}
