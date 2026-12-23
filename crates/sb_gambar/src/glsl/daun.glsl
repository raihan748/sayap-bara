// Cahaya pada tajuk: membungkus, tembus dari belakang, dan gelap di dalam.
vec3 terangDaun(vec3 al, vec3 n, vec3 rd, float ao, float sinar, float daun){
  float nl=dot(n,uCahaya.xyz); float l=mix(max(nl,0.0),clamp(nl*0.78+0.22,0.0,1.0),daun);
  float tembus=daun*pow(max(dot(rd,uCahaya.xyz),0.0),3.0)*0.75;
  vec3 amb=mix(uAmbB.rgb,uAmbA.rgb,n.y*0.5+0.5)*ao;
  return al*(uWarna.rgb*sinar*(l*mix(0.25,1.0,ao*ao)+tembus*vec3(1.05,1.0,0.45))+amb);
}
uniform vec4 uDaun[2]; uniform vec4 uLapis;
// Warna daun pulau ini; w mewarnai ulang dari terangnya saja.
vec3 ronaDaun(vec3 al, float r){ vec4 k=mix(uDaun[0],uDaun[1],r); return mix(al,vec3(dot(al,vec3(0.35,0.55,0.10))*1.35),k.w)*k.rgb; }
// Salju, abu, atau debu yang menumpuk di sisi atas.
vec3 lapisi(vec3 al, vec3 n){ return mix(al,uLapis.rgb,uLapis.w*0.72*smoothstep(0.25,0.95,n.y)); }
