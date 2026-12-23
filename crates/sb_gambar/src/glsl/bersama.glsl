layout(std140) uniform Bingkai {
  mat4 uVP, uBalik, uBayangM;
  vec4 uKam;      // posisi kamera, waktu
  vec4 uCahaya;   // arah cahaya utama, porsi hari sejak terbit atau sampai terbenam
  vec4 uWarna;    // cahaya utama (linear), malam 0..1
  vec4 uAtas;     // langit atas (layar), 0 pagi / 1 sore
  vec4 uCakra;    // langit cakrawala (layar), kerapatan udara
  vec4 uPijar;    // pijar matahari (layar), kabut lembah
  vec4 uAmbA;     // cahaya dari langit (linear), geser awan
  vec4 uAmbB;     // cahaya dari tanah (linear), dorongan laju
  vec4 uMatahari; // arah matahari sebenarnya, 0
  vec4 uBulan;    // arah bulan, 0
  vec4 uLayar;    // lebar, tinggi, 1/lebar, 1/tinggi
};
const float PETA=4096.0;
// pulau 0..6: Arunika, Gurun, Segara, Himawan, Geni, Mega, Arcapada
int pulau(){ return int(clamp(uMatahari.w+0.5,0.0,6.0)); }
const float TEBAL_UDARA[7]=float[7](1.0,1.15,0.85,0.8,1.5,0.9,1.1);

vec3 langit(vec3 d){
  float h=max(d.y,0.0);
  vec3 c=mix(uCakra.rgb,uAtas.rgb,1.0-exp(-h*3.2));
  float s=max(dot(d,uCahaya.xyz),0.0), s2=s*s;
  c+=uPijar.rgb*(0.30*s2*s2*s+0.28*pow(s,34.0))*(1.0-0.45*h);
  // terlalu terang: jaga ronanya, jangan potong kanal merah saja (hasilnya kuning kehijauan)
  float m=max(c.r,max(c.g,c.b)); return m>1.0?mix(c/m,vec3(1.0),(1.0-1.0/m)*0.75):c;
}
// Udara: makin jauh makin menyatu dengan langit, ditambah kabut yang mengendap di lembah.
vec3 kabut(vec3 c, vec3 r){
  float d=length(r); vec3 a=r/max(d,0.001);
  float y0=max(uKam.y,0.0), y1=max(uKam.y+r.y,0.0), dy=y1-y0;
  float k=d*uCakra.w*TEBAL_UDARA[pulau()]*mix(1.0,0.5,clamp((y0+y1)/1300.0,0.0,1.0));
  float e0=exp(-y0/46.0), e1=exp(-y1/46.0);
  float lembah=abs(dy)>1.0 ? (e0-e1)*46.0/dy : e0;
  float f=1.0-exp(-k*sqrt(k)*1.15-d*lembah*uPijar.w);
  return mix(c,langit(vec3(a.x,max(a.y,0.0)*0.35+0.015,a.z)),f);
}
// Linear ke layar, sudah termasuk pemetaan nada.
vec3 tampil(vec3 x){
  x*=0.86; x=(x*(2.51*x+0.03))/(x*(2.43*x+0.59)+0.14);
  return pow(clamp(x,0.0,1.0),vec3(0.4545));
}
vec2 petaUV(vec2 p){ return p/PETA+0.5; }
