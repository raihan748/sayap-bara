in vec2 vU; flat in vec4 vC; flat in vec3 vD; out vec4 oC;
float acak(vec2 p){ return fract(sin(dot(p,vec2(127.1,311.7)))*43758.5453); }
float derau(vec2 p){ vec2 i=floor(p), f=fract(p); f=f*f*(3.0-2.0*f); return mix(mix(acak(i),acak(i+vec2(1.0,0.0)),f.x),mix(acak(i+vec2(0.0,1.0)),acak(i+vec2(1.0,1.0)),f.x),f.y); }
// Keluaran dikalikan alfa; alfanya sekaligus kekuatan bloom, jadi alfa kecil berarti cahaya yang menambah.
void main(){
  vec2 p=vU; float r=length(p), t=uKam.w, b=vD.z, w=max(fwidth(p.x),fwidth(p.y))+0.01; int j=int(vD.x+0.5);
  vec3 c=vC.rgb; float k=0.0, tutup=mix(0.2,0.85,vD.y);
  if(j==0){ float inti=exp(-r*r*14.0); k=(exp(-r*r*3.5)*0.75+inti*0.5)*smoothstep(1.0,0.5,r); c=mix(c,vec3(1.0),inti*0.6); }
  else if(j==1){
    float n=derau(vec2(p.x*2.5+b*17.0,p.y*2.0-t*4.0))*0.65+derau(vec2(p.x*5.0,p.y*4.0-t*7.0+b*31.0))*0.35;
    float x=p.x+(n-0.5)*0.55*(p.y+1.0), h=(p.y+0.75)/1.7, lebar=0.62*sqrt(max(1.0-h,0.0))*smoothstep(-0.25,0.2,h);
    k=smoothstep(lebar,lebar*0.25,abs(x))*smoothstep(1.0,0.75,r)*(0.7+0.5*n);
    float panas=smoothstep(0.45,0.0,length(vec2(x*1.6,p.y+0.35)));
    c=mix(mix(c*vec3(0.85,0.45,0.35),c,smoothstep(0.6,-0.2,p.y)),vec3(1.0,0.95,0.75),panas);
  } else if(j==2){
    float n=derau(p*2.2+b*23.0+vec2(0.0,-t*0.35))*0.6+derau(p*4.6-b*11.0+vec2(t*0.25,0.0))*0.4;
    k=smoothstep(1.0,0.25,r+(0.5-n)*0.7)*smoothstep(1.0,0.8,r)*(0.55+0.45*n); c*=0.75+0.5*n+0.15*p.y; tutup=1.0;
  } else if(j==3){
    vec2 q=abs(p); vec2 s=abs(vec2(p.x+p.y,p.x-p.y))*0.7071;
    float sudut=exp(-sqrt(q.x*q.y)*11.0)+exp(-sqrt(s.x*s.y)*16.0)*0.45, inti=exp(-r*r*22.0);
    k=(sudut*smoothstep(1.0,0.2,r)+inti)*smoothstep(1.0,0.8,r); c=mix(c,vec3(1.0),inti*0.7);
  } else if(j==4){
    float h=p.y*0.5+0.5, lebar=0.62*sin(3.14159*clamp(h,0.0,1.0))*(0.55+0.45*h);
    float d=abs(p.x+0.12*sin(h*3.14159))-lebar; k=smoothstep(w,-w,d)*step(abs(p.y),0.98);
    float tulang=smoothstep(0.03+w,0.0,abs(p.x+0.12*sin(h*3.14159)))*step(h,0.75);
    c=mix(c*(0.7+0.45*h),vec3(1.0,0.94,0.80),tulang*0.6+smoothstep(-0.12,0.0,d)*0.35); tutup=mix(0.7,1.0,vD.y);
  } else if(j==5){
    float a=atan(p.y,p.x), s=mod(a+0.5236,1.0472)-0.5236; vec2 q=vec2(cos(s),abs(sin(s)))*r;
    float d=q.y; d=min(d,max(abs((q.x-0.45)*0.866-q.y*0.5),q.y-0.22)); d=min(d,max(abs((q.x-0.66)*0.866-q.y*0.5),q.y-0.14));
    k=max(smoothstep(0.045+w,0.045-w,d)*step(r,0.92),smoothstep(0.17+w,0.17-w,r))+exp(-r*r*5.0)*0.25*smoothstep(1.0,0.6,r); c=mix(c,vec3(1.0),0.35); tutup=mix(0.5,0.9,vD.y);
  } else if(j==6){
    float e=length(p*vec2(1.0,0.95)), inti=exp(-p.x*p.x*18.0-p.y*p.y*3.0);
    k=(exp(-p.x*p.x*6.0)*0.6+inti*0.6)*smoothstep(1.0,0.2,abs(p.y))*smoothstep(1.3,0.8,e); c=mix(c,vec3(1.0,0.96,0.82),inti*0.7);
  } else {
    float denyut=0.7+0.3*sin(t*3.0+b*40.0), inti=exp(-r*r*40.0);
    k=(inti+exp(-r*r*5.0)*0.45*denyut)*smoothstep(1.0,0.6,r); c=mix(c,vec3(1.0,0.98,0.80),inti);
  }
  float a=clamp(k,0.0,1.0)*vC.a; if(a<0.004) discard; oC=vec4(c*a,a*tutup);
}
