// Pendar pelita (letaknya dari cahaya.rs) dan kunang-kunang (tanpa data titik: tempatnya dihitung dari nomornya).
layout(location=4) in vec4 aI; // pelita: letak, jari
layout(location=5) in vec4 aJ; // pelita: kuat, biru, acak, kerlip
uniform vec4 uPusat; // kunang-kunang: tengah kotak, kuat 0..1
uniform vec4 uKotak; // ukuran kotak, 0 pelita / 1 kunang-kunang
out vec2 vU; flat out vec4 vJ; out float vA; out vec3 vR;
float acak(float n){ return fract(sin(n*12.9898+4.1414)*43758.5453); }
void main(){
  vec3 p; float r, lebar; vec2 k=vec2(gl_VertexID&1,gl_VertexID>>1)*2.0-1.0; vU=k;
  if(uKotak.w<0.5){ p=aI.xyz; r=aI.w; lebar=4.0; vA=aJ.x; vJ=vec4(0.0,aJ.yzw); }
  else {
    float id=float(gl_InstanceID), t=uKam.w, g=acak(id+251.1); vec3 s=vec3(acak(id+1.0),acak(id+71.3),acak(id+163.7));
    vec3 hanyut=vec3(sin(t*0.31+g*40.0)*4.0,sin(t*0.47+g*90.0)*2.5+t*0.25,cos(t*0.27+g*60.0)*4.0);
    vec3 q=fract(s+(hanyut-uPusat.xyz)/uKotak.xyz)-0.5; p=uPusat.xyz+q*uKotak.xyz;
    vec3 e=smoothstep(vec3(0.5),vec3(0.38),abs(q)); float d=distance(p,uKam.xyz);
    vA=smoothstep(g*0.8,g*0.8+0.2,uPusat.w)*e.x*e.y*e.z;
    r=0.05+0.09*g; vA*=(0.25+0.75*pow(0.5+0.5*sin(t*(0.8+g*1.6)+g*50.0),2.0))*smoothstep(1.5,7.0,d)*smoothstep(uKotak.x*0.5,uKotak.x*0.25,d);
    // yang sangat jauh tetap paling kecil beberapa piksel supaya tidak berkedip
    float kecil=d*uLayar.w*1.1; vA*=mix(1.0,clamp(r/kecil,0.0,1.0),0.65); r=max(r,kecil); lebar=3.0; vJ=vec4(1.0,0.0,g,1.0);
  }
  vec3 z=normalize(uKam.xyz-p), kanan=normalize(cross(vec3(0.0,1.0,0.0),z)), atas=cross(z,kanan); vec2 o=k*r*lebar;
  vR=p-uKam.xyz; gl_Position=vA<0.004?vec4(2.0,2.0,2.0,1.0):uVP*vec4(p+kanan*o.x+atas*o.y,1.0);
}
