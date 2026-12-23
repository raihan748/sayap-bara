// Butir cahaya tanpa data titik: tempatnya dihitung dari nomornya, lalu dibungkus di dalam kotak.
uniform vec4 uPusat; // tengah kotak, kuat 0..1
uniform vec4 uKotak; // ukuran kotak, 0 pelita / 1 kunang-kunang
uniform vec4 uRaka;  // tempat pelita biru, 0 tidak ada
out vec2 vU; flat out vec4 vJ; out float vA; out vec3 vR;
float acak(float n){ return fract(sin(n*12.9898+4.1414)*43758.5453); }
void main(){
  float id=float(gl_InstanceID), t=uKam.w, g=acak(id+251.1); vec3 s=vec3(acak(id+1.0),acak(id+71.3),acak(id+163.7)); bool pelita=uKotak.w<0.5;
  vec3 hanyut=pelita?vec3(t*1.7+sin(t*0.21+g*40.0)*5.0,t*(1.1+g*1.3),t*0.6+cos(t*0.17+g*70.0)*5.0):vec3(sin(t*0.31+g*40.0)*4.0,sin(t*0.47+g*90.0)*2.5+t*0.25,cos(t*0.27+g*60.0)*4.0);
  vec3 q=fract(s+(hanyut-uPusat.xyz)/uKotak.xyz)-0.5; vec3 p=uPusat.xyz+q*uKotak.xyz;
  bool raka=pelita&&gl_InstanceID==0; if(raka) p=uRaka.xyz;
  vec3 e=smoothstep(vec3(0.5),vec3(0.38),abs(q)); float d=distance(p,uKam.xyz);
  vA=raka?uRaka.w:smoothstep(g*0.8,g*0.8+0.2,uPusat.w)*e.x*e.y*e.z;
  float r;
  if(pelita){ r=mix(1.5,2.5,acak(id+9.0)); vA*=smoothstep(9.0,26.0,d); }
  else { r=0.05+0.09*g; vA*=(0.25+0.75*pow(0.5+0.5*sin(t*(0.8+g*1.6)+g*50.0),2.0))*smoothstep(1.5,7.0,d)*smoothstep(uKotak.x*0.5,uKotak.x*0.25,d); }
  // yang sangat jauh tetap paling kecil beberapa piksel supaya tidak berkedip
  float kecil=d*uLayar.w*(pelita?2.2:1.1); vA*=mix(1.0,clamp(r/kecil,0.0,1.0),0.65); r=max(r,kecil);
  vec2 k=vec2(gl_VertexID&1,gl_VertexID>>1)*2.0-1.0; vU=k; vJ=vec4(pelita?0.0:1.0,raka?1.0:0.0,g,0.72+0.28*sin(t*(5.0+g*4.0)+g*80.0)*sin(t*2.3+g*30.0));
  vec3 z=normalize(uKam.xyz-p), kanan=normalize(cross(vec3(0.0,1.0,0.0),z)), atas=cross(z,kanan);
  float m=pelita?sin(t*0.6+g*60.0)*0.10:0.0; vec2 o=mat2(cos(m),sin(m),-sin(m),cos(m))*k*r*(pelita?4.0:3.0);
  vec3 w=p+kanan*o.x+atas*o.y; vR=p-uKam.xyz; gl_Position=vA<0.004?vec4(2.0,2.0,2.0,1.0):uVP*vec4(w,1.0);
}
