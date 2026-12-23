uniform sampler2D uA,uB,uC; uniform vec4 uL; uniform float uLaju; uniform vec4 uTirai; in vec2 vU; out vec4 oC;
void main(){
  vec2 q=vU-0.5; float r=dot(q,q); vec2 u=vU;
  vec3 c=textureLod(uA,u,0.0).rgb;
  if(uL.w>0.0){ vec3 s=textureLod(uA,u+vec2(uL.x,0.0),0.0).rgb+textureLod(uA,u-vec2(uL.x,0.0),0.0).rgb+textureLod(uA,u+vec2(0.0,uL.y),0.0).rgb+textureLod(uA,u-vec2(0.0,uL.y),0.0).rgb; c=clamp(c+(c-s*0.25)*uL.w,0.0,1.0); }
  if(uLaju>0.02&&r>0.06){ vec3 s=c; for(int i=1;i<5;i++) s+=textureLod(uA,u-q*float(i)*0.012*uLaju*smoothstep(0.06,0.40,r),0.0).rgb; c=s*0.2; }
  if(uL.z>0.5){ vec3 b=textureLod(uB,u,0.0).rgb*0.55+textureLod(uC,u,0.0).rgb; c=1.0-(1.0-c)*(1.0-min(b,vec3(0.96))); }
  // sentuhan warna: bayangan sedikit kebiruan, terang sedikit hangat
  float l=dot(c,vec3(0.299,0.587,0.114)); c=mix(vec3(l),c,1.10); c+=mix(vec3(-0.008,0.0,0.016),vec3(0.014,0.006,-0.012),l); c=mix(c,c*c*(3.0-2.0*c),0.22);
  c*=1.0-r*0.42; oC=vec4(mix(c,uTirai.rgb,uTirai.a),1.0);
}
