uniform sampler2D uA,uB; uniform float uTepi;
in vec2 vU; in vec3 vW; flat in vec3 vX; flat in vec3 vY; flat in vec3 vZ; flat in vec4 vS; out vec4 oC;
void main(){
  vec4 t=texture(uA,vU,-0.4); float a=smoothstep(0.12,0.62,t.a); if(a<uTepi||hilang(vS.z)) discard;
  vec4 k=texture(uB,vU,-0.4); vec3 m=k.xyz*2.0-1.0; vec3 n=normalize(vX*m.x+vY*m.y+vZ*m.z);
  vec3 rel=vW-uKam.xyz; vec3 al=t.rgb*t.rgb; al=lapisi(mix(al,ronaDaun(al,vS.y),vS.w),n); vec3 c=terangDaun(al,n,-vZ,k.a,vS.x,vS.w);
  oC=vec4(kabut(tampil(c),rel),a);
}
