in vec4 vQ; in vec3 vR; out vec4 oC; // panjang (m), sisi -1..1, umur 0..1, kuat
float acak(vec2 p){ return fract(sin(dot(p,vec2(12.9898,78.233)))*43758.5453); }
float helai(float x,float l){ x/=l; return exp(-x*x); }
void main(){
  // sehelai sutra cahaya: muda berpola parang samar, lalu terurai menjadi tiga benang yang saling menjauh
  float u=vQ.x, v=vQ.y, a=vQ.z, w=fwidth(v), g=u*0.32-uKam.w*0.4, urai=smoothstep(0.03,0.60,a);
  float inti=helai(v-0.16*urai*sin(g),mix(0.30,0.11,urai)+w), kain=(1.0-v*v)*(1.0-urai)*0.42;
  float benang=helai(v-0.10-0.44*urai-0.14*urai*sin(g*1.31+2.0),0.075+w)+helai(v+0.10+0.44*urai-0.14*urai*sin(g*0.83+4.1),0.075+w);
  float x=u*0.42+v*0.34+sin(v*2.6)*0.10-uKam.w*0.35, k=abs(fract(x)-0.5)*2.0, l=fwidth(u)*0.42;
  float parang=mix(1.0,0.62+0.76*smoothstep(0.25,0.75,k),smoothstep(0.30,0.08,l)*(1.0-urai));
  // percik jarang, bulat, dan berkelip sendiri-sendiri
  vec2 c=vec2(u*1.1,v*1.5+1.5), n=floor(c); float r=acak(n), q=length((fract(c)-0.5-0.5*(vec2(acak(n+7.0),acak(n+3.0))-0.5))*vec2(0.91,0.45));
  float bara=smoothstep(0.045+l,0.0,q)*step(0.72,r)*(0.5+0.5*sin(uKam.w*5.0+r*90.0))*smoothstep(0.05,0.3,a)*smoothstep(0.25,0.06,l);
  float pudar=pow(1.0-a,1.5)*smoothstep(0.0,0.05,a), t=(kain*parang+inti*mix(0.85,0.50,urai)+benang*mix(0.18,0.34,urai)+bara*0.9)*pudar*vQ.w*smoothstep(1.0,0.86,abs(v))*smoothstep(8.0,24.0,length(vR));
  t=min(t,1.0); vec3 rona=mix(vec3(1.0,0.72,0.30),vec3(1.0,0.38,0.10),smoothstep(0.0,0.7,a)); rona=mix(rona,vec3(1.0,0.93,0.72),inti*(1.0-urai)*0.75); oC=vec4(rona*t,t*0.60);
}
