in vec2 vU; in vec3 vR; flat in vec4 vC; flat in vec2 vD; out vec4 oC; // (meter melintang, tinggi 0..1), (sisi, tinggi m)
float acak(vec2 p){ return fract(sin(dot(p,vec2(127.1,311.7)))*43758.5453); }
float derau(vec2 p){ vec2 i=floor(p), f=fract(p); f=f*f*(3.0-2.0*f); return mix(mix(acak(i),acak(i+vec2(1.0,0.0)),f.x),mix(acak(i+vec2(0.0,1.0)),acak(i+vec2(1.0,1.0)),f.x),f.y); }
void main(){
  float h=vU.y, t=uKam.w, s=vD.x; vec2 q=vec2(vU.x,h*vD.y)/max(vD.y*0.22,0.5);
  float n=derau(q+vec2(0.0,-t*2.0))*0.65+derau(q*2.7+vec2(t*0.8,-t*3.0))*0.35;
  vec3 air=mix(vec3(0.03,0.16,0.42),vec3(0.10,0.72,0.66),smoothstep(0.05,0.8,h));
  air=mix(air,vC.rgb,0.35);
  // sisik ombak: busur bertingkat
  vec2 g=vec2(q.x*0.8+0.5*mod(floor(q.y*1.4),2.0),q.y*1.4); vec2 f=vec2(fract(g.x)-0.5,fract(g.y));
  float l=length(f), w=fwidth(q.x+q.y)*1.2+0.03, busur=smoothstep(0.09+w,0.09-w,abs(fract(l*3.0)-0.5)/3.0)*step(l,0.62);
  float buih=max(smoothstep(0.72,0.9,h+(n-0.5)*0.45),smoothstep(0.14,0.0,h+(n-0.5)*0.18));
  vec3 c=mix(air+busur*0.14,vec3(0.90,0.98,0.96),buih);
  float a=clamp(0.62+buih*0.35+busur*0.12,0.0,1.0)*vC.a*smoothstep(1.0,0.7,abs(s))*smoothstep(1.0,0.93,h+(n-0.5)*0.12)*clamp((length(vR)-1.0)/8.0,0.0,1.0);
  if(a<0.004) discard;
  oC=vec4(c*a,a*(0.3+0.4*buih));
}
