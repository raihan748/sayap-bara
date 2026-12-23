in vec4 vQ; in vec3 vR; out vec4 oC; // panjang (m), sisi -1..1, umur 0..1, kuat
float acak(vec2 p){ return fract(sin(dot(p,vec2(12.9898,78.233)))*43758.5453); }
void main(){
  // bilah parang: garis miring melekuk seperti huruf S, dengan mlinjon di sela-selanya
  float u=vQ.x, v=vQ.y, a=vQ.z; float k=fract(u*0.42+v*0.34+sin(v*2.6)*0.10-uKam.w*0.35);
  float w=fwidth(u*0.42)+0.03, bilah=smoothstep(0.10-w,0.10+w,k)*smoothstep(0.62+w,0.62-w,k); float mlinjon=smoothstep(0.13+w,0.13-w,abs(k-0.81)+abs(v)*0.20);
  float isi=max(bilah,mlinjon), lunak=1.0-v*v, pudar=pow(1.0-a,1.6)*smoothstep(0.0,0.05,a);
  float pola=mix(0.55,isi,smoothstep(160.0,40.0,length(vR))*smoothstep(0.35,0.10,w)); float tepi=smoothstep(0.62,0.92,abs(v))*smoothstep(1.0,0.92,abs(v));
  // makin tua makin terurai menjadi percik
  vec2 g=vec2(u*5.0,v*1.5+0.5); float percik=acak(floor(g)), bulat=smoothstep(0.55,0.15,length(fract(g)-0.5)); float urai=smoothstep(0.03,0.42,a);
  float inti=exp(-v*v*7.0), utuh=(pola*0.55*lunak+inti*0.55)*(1.0-urai*0.94), bara=bulat*smoothstep(a*0.8,a*0.8+0.15,percik)*urai*1.25*lunak;
  float l=(utuh+bara)*pudar*vQ.w*smoothstep(0.0,0.25,lunak)*smoothstep(8.0,24.0,length(vR));
  l=min(l,1.0); vec3 c=mix(vec3(1.0,0.70,0.28),vec3(1.0,0.36,0.08),smoothstep(0.0,0.6,a)); c=mix(c,vec3(1.0,0.93,0.70),inti*(1.0-urai)*0.7); oC=vec4(c*l,l*0.62);
}
