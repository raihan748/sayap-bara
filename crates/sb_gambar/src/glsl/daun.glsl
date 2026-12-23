// Cahaya pada tajuk: membungkus, tembus dari belakang, dan gelap di dalam.
vec3 terangDaun(vec3 al, vec3 n, vec3 rd, float ao, float sinar, float daun){
  float nl=dot(n,uCahaya.xyz); float l=mix(max(nl,0.0),clamp(nl*0.78+0.22,0.0,1.0),daun);
  float tembus=daun*pow(max(dot(rd,uCahaya.xyz),0.0),3.0)*0.75;
  vec3 amb=mix(uAmbB.rgb,uAmbA.rgb,n.y*0.5+0.5)*ao;
  return al*(uWarna.rgb*sinar*(l*mix(0.25,1.0,ao*ao)+tembus*vec3(1.05,1.0,0.45))+amb);
}
vec3 ronaDaun(float r){ return mix(vec3(0.50,0.62,0.60),vec3(0.86,0.76,0.58),r); }
