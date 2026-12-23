// Tiga lapis kerucut dari nomor titik: 24 sisi x 8 tingkat.
layout(location=0) in vec4 aA; // dasar, jari
layout(location=1) in vec4 aB; // tinggi, putar
layout(location=2) in vec4 aC; // warna
out vec2 vU; out vec3 vR; out vec3 vN; flat out vec4 vC; flat out vec2 vD;
void main(){
  int i=gl_VertexID/6, c=gl_VertexID%6; float lapis=float(gl_InstanceID%3);
  vec2 o=vec2(c==1||c==2||c==4?1.0:0.0,c==2||c==4||c==5?1.0:0.0);
  vec2 uv=(vec2(float(i%24),float(i/24))+o)/vec2(24.0,8.0);
  float h=uv.y, s=uv.x*6.28318, t=uKam.w;
  float r=aA.w*(0.18+0.82*pow(h,1.4))*(1.0-0.22*lapis);
  vec2 goyang=vec2(sin(t*1.7+h*4.0),cos(t*1.3+h*5.0))*aA.w*0.12*h;
  vec3 n=vec3(cos(s),0.0,sin(s));
  vec3 p=aA.xyz+n*r*(1.0+0.07*sin(s*3.0+h*11.0-aB.y*2.0))+vec3(goyang.x,h*aB.x*(1.0-0.06*lapis),goyang.y);
  float putar=aB.y*(1.0+0.35*lapis)/6.28318*(lapis==1.0?-0.6:1.0);
  vU=vec2(uv.x+putar,h); vR=p-uKam.xyz; vN=n; vC=aC; vD=vec2(lapis,0.0);
  gl_Position=uVP*vec4(p,1.0);
}
