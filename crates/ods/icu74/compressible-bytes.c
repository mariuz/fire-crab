#include <stdio.h>
#include <string.h>
#include <stdint.h>
typedef void C; typedef uint16_t U;
C* ucol_open_74(const char*,int*); void ucol_setAttribute_74(C*,int,int,int*); int ucol_getSortKey_74(C*,const U*,int,uint8_t*,int);
int main(){int st=0;C*c=ucol_open_74("",&st);ucol_setAttribute_74(c,5,0,&st);int r[256];memset(r,-1,sizeof r);int mixed=0;
for(uint32_t cp=1;cp<0x110000;cp++){if(cp>=0xD800&&cp<0xE000)continue;U b[8];int n=0;for(int t=0;t<2;t++){if(cp<0x10000)b[n++]=cp;else{b[n++]=0xD7C0+(cp>>10);b[n++]=0xDC00|(cp&0x3FF);}}
uint8_t k[99],k2[99];int l=ucol_getSortKey_74(c,b,n/2,k,99)-1,l2=ucol_getSortKey_74(c,b,n,k2,99)-1;if(l<2||l>4)continue;int v=l2==2*l-1?1:l2==2*l?0:-2;if(v<0)continue;if(r[k[0]]==-1)r[k[0]]=v;else if(r[k[0]]!=v){mixed++;}}
fprintf(stderr,"mixed %d\n",mixed);printf("compressible_bytes = [");for(int i=0;i<256;i++)printf("%s%s",r[i]==1?"true":"false",i<255?",":"]\n");for(int i=0;i<256;i++)if(r[i]!=-1)fprintf(stderr,"%02X=%d ",i,r[i]);fprintf(stderr,"\n");}
