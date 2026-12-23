uniform sampler2D uA; uniform vec4 uRona, uBentuk; in vec2 vU; in vec3 vR; flat in vec3 vL; in float vF; out vec4 oC;
void main(){
  vec4 t=texture(uA,vU); if(t.a*vF<0.01) discard; vec3 k=t.rgb/t.a; vec3 n=vec3(k.xy*2.0-1.0,0.0); n.z=sqrt(max(1.0-dot(n.xy,n.xy),0.0));
  vec3 rd=normalize(vR); float s=max(dot(rd,uCahaya.xyz),0.0), siang=1.0-uWarna.w;
  float l=clamp(dot(n,vL)*0.55+0.50,0.0,1.0); l=smoothstep(0.18,0.95,l)*(0.45+0.65*k.b);
  // cahaya yang menembus: awan membelakangi matahari tetap terang, paling terang di bagian tipis
  l=mix(l,1.0,siang*clamp(0.34+0.34*s*s+0.42*n.y,0.0,0.92)*(1.20-0.4*k.b));
  // jenjang seperti batik megamendung: pita-pita warna dengan tepi lembut
  if(uBentuk.y>0.0){ float j=l*uBentuk.y; l=mix(l,(floor(j)+smoothstep(0.38,0.62,fract(j)))/uBentuk.y,0.85); }
  vec3 terang=mix(uCakra.rgb,vec3(1.0),0.66*siang); terang=mix(terang,terang*(0.35+0.75*uPijar.rgb)+uPijar.rgb*0.16,0.72);
  vec3 gelap=mix(uAtas.rgb,uCakra.rgb,0.42)*mix(0.72,0.92,k.b);
  vec3 c=mix(gelap,min(terang,vec3(1.0)),l);
  c*=uRona.rgb; c=mix(c,c*mix(0.42,0.95,l)+uPijar.rgb*vec3(0.34,0.13,0.05)*smoothstep(0.25,-0.75,n.y),uRona.w);
  float tepi=pow(1.0-t.a,1.2)*4.0*t.a+0.12; c+=uPijar.rgb*(pow(s,7.0)*0.60*tepi+pow(s,60.0)*0.5*tepi);
  float a=t.a*vF; float d=length(vR); vec3 udara=langit(vec3(rd.x,max(rd.y,0.0)*0.5+0.01,rd.z)); c=mix(c,udara,(1.0-exp(-d*uCakra.w*0.85))*0.8);
  oC=vec4(min(c,vec3(1.0)),a);
}
