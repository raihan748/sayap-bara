uniform sampler2D uDerau; in vec2 vQ; flat in vec4 vA; flat in float vZ; out vec4 oC;
void main(){
  vec2 s=vQ*0.085+vA.xy; vec2 e=vec2(0.02,0.0);
  #define D(p) (textureLod(uDerau,p,2.0).r*0.70+textureLod(uDerau,(p)*2.3+0.4,2.5).r*0.30)
  float n=D(s), r=length(vQ)+(0.5-n)*0.85; float a=smoothstep(1.0,0.72,r); if(a<0.004) discard;
  vec2 g=vec2(D(s+e.xy)-n,D(s+e.yx)-n)/0.02*0.085; float z=sqrt(max(1.0-min(r*r,1.0),0.0));
  vec3 nn=normalize(vec3(vQ*0.90-g*1.1,z+0.30));
  float celah=clamp(0.42+0.40*z+0.30*(n-0.5)+0.22*vZ,0.0,1.0)*mix(0.80,1.0,vA.z);
  oC=vec4(nn.xy*0.5+0.5,celah,1.0)*a;
}
