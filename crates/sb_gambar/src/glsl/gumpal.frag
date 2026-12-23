uniform sampler2D uDerau; in vec2 vQ; flat in vec4 vA; flat in float vZ; in vec2 vG; out vec4 oC;
void main(){
  vec2 s=vQ*0.085+vA.xy; vec2 e=vec2(0.02,0.0);
  #define D(p) (textureLod(uDerau,p,1.0).r*0.60+textureLod(uDerau,(p)*2.6+0.4,1.0).g*0.40)
  float n=D(s), r=length(vQ)+(0.5-n)*1.05; float a=smoothstep(1.0,0.58,r); if(a<0.004) discard;
  vec2 g=vec2(D(s+e.xy)-n,D(s+e.yx)-n)/0.02*0.085; float z=sqrt(max(1.0-min(r*r,1.0),0.0));
  vec3 bola=normalize(vec3(vQ*0.90-g*0.9,z+0.35)), utuh=normalize(vec3(vG.x*1.0,vG.y*1.5+0.25,0.55)); vec3 nn=normalize(mix(bola,utuh,0.52));
  float celah=clamp(0.55+0.26*z+0.30*(n-0.5)+0.18*vZ,0.0,1.0)*mix(0.80,1.0,vA.z);
  oC=vec4(nn.xy*0.5+0.5,celah,1.0)*a;
}
