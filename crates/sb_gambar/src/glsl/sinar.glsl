uniform sampler2D uSurya, uDerau;
uniform sampler2DShadow uBayang;
// Bayangan gunung, pohon, dan rumah sepanjang hari, dari satu bacaan tekstur.
// Empat titik dibandingkan dulu baru dibaurkan, supaya tepinya lembut dan tidak bersudut.
float sinarSurya(vec2 uv){
  vec2 p=uv*1024.0-0.5; ivec2 i=ivec2(floor(p)); vec2 f=smoothstep(0.0,1.0,fract(p)); ivec2 m=ivec2(1023);
  vec2 a=texelFetch(uSurya,clamp(i,ivec2(0),m),0).rg, b=texelFetch(uSurya,clamp(i+ivec2(1,0),ivec2(0),m),0).rg;
  vec2 c=texelFetch(uSurya,clamp(i+ivec2(0,1),ivec2(0),m),0).rg, d=texelFetch(uSurya,clamp(i+1,ivec2(0),m),0).rg;
  vec4 s=uAtas.w<0.5?vec4(a.r,b.r,c.r,d.r):vec4(a.g,b.g,c.g,d.g);
  s=smoothstep(-0.012,0.018,uCahaya.w-s);
  return mix(mix(s.x,s.y,f.x),mix(s.z,s.w,f.x),f.y);
}
float bayangAwan(vec2 p){
  float n=textureLod(uDerau,(p+uCahaya.xz*300.0)/2300.0-vec2(uAmbA.w,0.0)/2300.0,1.0).r;
  return mix(1.0,0.42,smoothstep(0.54,0.68,n)*(1.0-uWarna.w*0.6));
}
float bayangNaga(vec3 w){
  vec4 p=uBayangM*vec4(w,1.0); vec3 q=p.xyz*0.5+0.5;
  if(any(lessThan(q,vec3(0.01)))||any(greaterThan(q,vec3(0.99)))) return 1.0;
  float e=1.2/512.0, z=q.z-0.0012;
  return (textureLod(uBayang,vec3(q.xy+vec2(e,e*0.4),z),0.0)+textureLod(uBayang,vec3(q.xy+vec2(-e*0.4,e),z),0.0)
         +textureLod(uBayang,vec3(q.xy+vec2(-e,-e*0.4),z),0.0)+textureLod(uBayang,vec3(q.xy+vec2(e*0.4,-e),z),0.0))*0.25;
}
