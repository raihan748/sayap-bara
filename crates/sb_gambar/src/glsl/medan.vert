layout(location=0) in vec2 aP;
layout(location=1) in vec4 aPetak; // sudut dalam sel, langkah sel
uniform highp sampler2D uTinggi;
uniform float uJangkau;
out vec3 vW;
float tinggi(vec2 c){ return texelFetch(uTinggi,ivec2(c),0).r; }
void main(){
  float s=aPetak.z; vec2 c=aPetak.xy+aP*s; float h=tinggi(c);
  vec2 w=c*4.0-PETA*0.5;
  // menjelang batas tingkat, titik ganjil bergeser ke tetangga genapnya
  float d=distance(vec3(w.x,h,w.y),uKam.xyz), batas=uJangkau*s;
  float k=smoothstep(batas*0.72,batas*0.94,d);
  vec2 g=mod(aP,2.0)*s;
  if(k>0.0&&s<32.0&&(g.x+g.y)>0.0){ h=mix(h,tinggi(c-g),k); w-=g*4.0*k; }
  vW=vec3(w.x,h,w.y);
  gl_Position=uVP*vec4(vW,1.0);
}
