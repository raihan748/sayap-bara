// Jarak dalam satuan jari-jari lingkaran.
in vec2 vU; in vec3 vR; flat in vec4 vC; flat in vec4 vD; out vec4 oC;
vec2 acak2(vec2 p){ return fract(sin(vec2(dot(p,vec2(127.1,311.7)),dot(p,vec2(269.5,183.3))))*43758.5453); }
// Delapan motif batik di dalam sel persegi -1..1; hasilnya jarak ke garis.
float motif(int m, vec2 q){
  float l=length(q), s=atan(q.y,q.x);
  if(m==0){ float k=fract(q.x*0.8+q.y*0.55+0.16*sin(q.y*3.14159)); return min(abs(abs(k-0.5)-0.22)*0.95,abs(abs(q.x)+abs(q.y)-0.22)*0.707); } // parang
  if(m==1){ float c=abs(cos(s*4.0)); return min(abs(l-0.28-0.45*c*c*c*c)*0.6,abs(l-0.12)); } // truntum
  if(m==2){ vec2 p=vec2(q.x,(q.y+0.25)*1.5); float g=length(p)+0.09*sin(atan(p.y,p.x)*7.0); return max(abs(fract(g*2.6)-0.5)/3.2,g-0.95); } // mega mendung
  if(m==3){ vec2 p=abs(q); vec2 e=vec2(p.x+p.y,p.x-p.y)*0.7071; return min(abs(length(vec2((e.x-0.68)/0.56,e.y/0.33))-1.0)*0.33,abs(l-0.14)); } // kawung
  if(m==4){ float z=abs(fract(q.x*1.2)-0.5)*1.5-0.37; return min(abs(q.y-z-0.22),abs(q.y-z+0.34))*0.55; } // kilat
  if(m==5){ float g=q.y-0.24*sin(q.x*3.6); return min(abs(fract(g*1.7)-0.5)/1.7,abs(length(q-vec2(0.0,0.1))-0.3)); } // ombak
  if(m==6){ float kotak=max(abs(q.x),abs(q.y)), ketupat=(abs(q.x)+abs(q.y))*0.707; return min(min(abs(kotak-0.78),abs(ketupat-0.52)*1.0),abs(l-0.2)); } // ceplok
  // retak
  vec2 p=q*1.8, i=floor(p), f=fract(p); float a=8.0, b=8.0;
  for(int y=-1;y<=1;y++) for(int x=-1;x<=1;x++){ vec2 o=vec2(float(x),float(y)); float d=length(o+acak2(i+o)-f); if(d<a){ b=a; a=d; } else if(d<b) b=d; }
  return (b-a)*0.25;
}
float garis(float d, float lebar, float px){ return smoothstep(lebar+px,lebar-px,d); }
void main(){
  vec2 p=vU; float r=length(p), px=length(fwidth(p))*0.75+0.0005;
  float isi=0.0, cahaya=0.0;
  if(vD.x<-0.5){
    float t=vD.y*0.5, d=abs(r-1.0); isi=garis(d,t,px); cahaya=exp(-d/max(t*2.0,0.002))*0.45*smoothstep(vD.y*3.0,vD.y,d);
  } else {
    float buka=vD.z; if(r>1.08) discard;
    float tampak=smoothstep(buka*1.05,buka*1.05-0.08,r); int m=int(vD.x+0.5);
    float s=atan(p.y,p.x)/6.28318;
    // tiga ring berputar berlawanan
    float r0=0.12, r1=0.40, n=6.0, arah=1.0;
    if(r>0.68){ r0=0.68; r1=0.94; n=18.0; arah=0.6; } else if(r>0.40){ r0=0.40; r1=0.68; n=12.0; arah=-0.8; }
    if(r>r0&&r<r1){
      float u=fract((s+vD.w*arah/6.28318+(1.0-buka)*arah*0.25)*n)-0.5, tengah=(r0+r1)*0.5, setengah=(r1-r0)*0.5;
      vec2 q=vec2(u*6.28318*r/n,r-tengah)/setengah;
      float d=motif(m,q)*setengah, muat=smoothstep(0.98,0.82,abs(q.y));
      isi=garis(d,0.007,px)*muat; cahaya=exp(-d*45.0)*0.30*muat;
    }
    float ling=min(min(abs(r-0.12),abs(r-0.40)),min(abs(r-0.68),abs(r-0.94)));
    isi=max(isi,garis(ling,0.006,px));
    isi=max(isi,garis(abs(r-0.985),0.004,px)*0.8);
    float gigi=abs(fract((s-vD.w*0.08)*48.0)-0.5)*6.28318*r/48.0;
    isi=max(isi,garis(length(vec2(gigi,r-0.985)),0.012,px));
    cahaya+=exp(-ling*40.0)*0.25+exp(-r*r*9.0)*0.35+0.06*smoothstep(1.0,0.9,r);
    cahaya+=exp(-abs(r-buka)*30.0)*(1.0-buka)*0.8;
    isi*=tampak; cahaya*=tampak;
  }
  float dekat=clamp((length(vR)-0.8)/3.0,0.0,1.0);
  float a=clamp(isi+cahaya,0.0,1.0)*vC.a*dekat; if(a<0.004) discard;
  vec3 c=mix(vC.rgb,vec3(1.0,0.96,0.82),isi*0.45);
  oC=vec4(c*a,a*(0.45+0.3*isi));
}
